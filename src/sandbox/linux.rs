//! Linux enforcement: Landlock for the filesystem and TCP/UDP, plus a seccomp
//! filter for what Landlock does not cover on every kernel.
//!
//! Both are applied by `hk __sandbox-exec` to itself just before it executes
//! the step's program. Landlock domains and seccomp filters are inherited by
//! every child at any depth, survive `execve` and `setsid`, and cannot be
//! removed, so the whole process tree of the step is covered.
//!
//! The filesystem policy handles every write right the kernel knows and grants
//! them only beneath the step's private temp directory and its configured
//! writable paths. Reads and executes are not restricted.
//!
//! The seccomp filter makes the guarantee hold on every supported kernel:
//!
//! - Without network access, `socket` is refused for every family except
//!   netlink. That covers UDP, ICMP and vsock as well as TCP, and UNIX
//!   sockets, so a step cannot ask a process outside the sandbox (the systemd
//!   user manager over D-Bus, a tmux server, Docker) to write for it.
//!   Landlock only restricts connecting to pathname sockets from ABI 9
//!   (Linux 7.1). `socketpair` still works.
//! - `io_uring_setup` is refused, because io_uring operations do not pass
//!   through seccomp.
//! - `ioctl(TIOCSTI)` and `ioctl(TIOCLINUX)` are refused, so a step cannot type
//!   commands into the terminal hk runs in.

use std::ffi::{CString, OsStr, OsString};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

/// The first ABI with `LANDLOCK_ACCESS_FS_TRUNCATE` (Linux 6.2). Before it,
/// `truncate(2)` on a tracked file is not restricted.
pub(crate) const MIN_ABI: u32 = 3;

/// Lowers the Landlock ABI hk uses, to test what happens on an older kernel.
/// It can only lower it, so it cannot weaken the sandbox below `MIN_ABI`:
/// below that, hk refuses to run.
const ABI_CAP_ENV: &str = "__HK_SANDBOX_LANDLOCK_ABI_CAP";
/// Shared memory, writable by every sandboxed command (POSIX semaphores and
/// `multiprocessing` need it).
pub(super) const SHM: &str = "/dev/shm";

const FS_WRITE_FILE: u64 = 1 << 1;
const FS_REMOVE_DIR: u64 = 1 << 4;
const FS_REMOVE_FILE: u64 = 1 << 5;
const FS_MAKE_CHAR: u64 = 1 << 6;
const FS_MAKE_DIR: u64 = 1 << 7;
const FS_MAKE_REG: u64 = 1 << 8;
const FS_MAKE_SOCK: u64 = 1 << 9;
const FS_MAKE_FIFO: u64 = 1 << 10;
const FS_MAKE_BLOCK: u64 = 1 << 11;
const FS_MAKE_SYM: u64 = 1 << 12;
const FS_REFER: u64 = 1 << 13;
const FS_TRUNCATE: u64 = 1 << 14;
const FS_RESOLVE_UNIX: u64 = 1 << 16;

const NET_BIND_TCP: u64 = 1 << 0;
const NET_CONNECT_TCP: u64 = 1 << 1;
const NET_BIND_UDP: u64 = 1 << 2;
const NET_CONNECT_SEND_UDP: u64 = 1 << 3;

const SCOPE_ABSTRACT_UNIX_SOCKET: u64 = 1 << 0;
const SCOPE_SIGNAL: u64 = 1 << 1;

const CREATE_RULESET_VERSION: u32 = 1 << 0;
const RULE_PATH_BENEATH: libc::c_int = 1;

/// Rights that apply to a regular file (as opposed to a directory).
const FILE_WRITE_RIGHTS: u64 = FS_WRITE_FILE | FS_TRUNCATE;

#[repr(C)]
struct RulesetAttr {
    handled_access_fs: u64,
    handled_access_net: u64,
    scoped: u64,
}

#[repr(C, packed)]
struct PathBeneathAttr {
    allowed_access: u64,
    parent_fd: i32,
}

/// The Landlock ABI the running kernel supports, capped by `ABI_CAP_ENV`.
pub(crate) fn abi() -> Result<u32, String> {
    // SAFETY: the version query takes no attribute.
    let ret = unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            std::ptr::null::<RulesetAttr>(),
            0usize,
            CREATE_RULESET_VERSION,
        )
    };
    let abi = if ret < 0 {
        let err = std::io::Error::last_os_error();
        return Err(match err.raw_os_error() {
            Some(libc::ENOSYS) => {
                "the kernel has no Landlock support (Linux 6.2 or newer is required)".to_string()
            }
            Some(libc::EOPNOTSUPP) => {
                "Landlock is disabled on this system (add `landlock` to the `lsm=` boot parameter)"
                    .to_string()
            }
            _ => format!("cannot query Landlock: {err}"),
        });
    } else {
        ret as u32
    };
    let cap = std::env::var(ABI_CAP_ENV)
        .ok()
        .and_then(|cap| cap.parse::<u32>().ok());
    Ok(cap.map_or(abi, |cap| abi.min(cap)))
}

/// Whether this system can enforce the sandbox, and what it enforces.
pub(crate) fn support() -> Result<String, String> {
    if seccomp_arch().is_none() {
        return Err(format!(
            "the sandbox supports x86_64, aarch64 and riscv64, not {}",
            std::env::consts::ARCH
        ));
    }
    let abi = abi()?;
    if abi < MIN_ABI {
        return Err(format!(
            "the kernel's Landlock ABI is {abi}; hk needs ABI {MIN_ABI} (Linux 6.2) or newer"
        ));
    }
    // SAFETY: PR_GET_SECCOMP takes no pointer arguments.
    if unsafe { libc::prctl(libc::PR_GET_SECCOMP, 0, 0, 0, 0) } < 0 {
        return Err("the kernel has no seccomp support".to_string());
    }
    probe()?;
    Ok(format!("Landlock ABI {abi} and seccomp"))
}

/// Installs the sandbox in a child launcher and checks that it holds.
///
/// Querying the ABI does not prove this process may install the restrictions:
/// a container's seccomp policy can allow the queries and refuse
/// `landlock_restrict_self` or `PR_SET_SECCOMP`. Without this, hk would find
/// out at the first read command, after stashing and running earlier steps.
fn probe() -> Result<(), String> {
    // The refused write has to land outside every path the sandbox always
    // allows, so not under /dev/shm even when TMPDIR is there. Only hk's own
    // cache directory is created if missing; the first candidate that takes
    // a directory is used.
    let _ = std::fs::create_dir_all(&*crate::env::HK_CACHE_DIR);
    let mut last_err = None;
    let dir = [
        std::env::temp_dir(),
        crate::env::HK_CACHE_DIR.clone(),
        crate::env::HOME_DIR.clone(),
    ]
    .into_iter()
    .filter(|dir| {
        // /dev/shm may be a symlink (to /run/shm); Landlock follows it.
        let shm = Path::new(SHM).canonicalize();
        dir.canonicalize().is_ok_and(|dir| {
            dir.is_dir()
                && !dir.starts_with(SHM)
                && !shm.as_ref().is_ok_and(|shm| dir.starts_with(shm))
        })
    })
    .find_map(|base| {
        tempfile::Builder::new()
            .prefix("hk-sandbox-probe-")
            .tempdir_in(&base)
            .map_err(|err| last_err = Some(format!("{}: {err}", base.display())))
            .ok()
    })
    .ok_or_else(|| match last_err {
        Some(err) => format!("cannot create a temp directory for the sandbox probe: {err}"),
        None => "found no directory outside /dev/shm for the sandbox probe".to_string(),
    })?;
    let writable = dir.path().join("writable");
    std::fs::create_dir(&writable)
        .map_err(|err| format!("cannot create a temp directory for the sandbox probe: {err}"))?;
    // The launcher refuses a writable path that resolves through a symlink,
    // as a canonical one never does.
    let writable = writable
        .canonicalize()
        .map_err(|err| format!("{}: {err}", writable.display()))?;
    let hk = std::env::current_exe()
        .map_err(|err| format!("cannot find hk's executable for the sandbox probe: {err}"))?;
    let output = std::process::Command::new(hk)
        .arg(super::LAUNCHER_ARG)
        .arg("--write")
        .arg(&writable)
        .arg("--probe")
        .arg(dir.path())
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|err| format!("cannot run the sandbox probe: {err}"))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr);
    let detail = stderr
        .trim()
        .strip_prefix("hk: sandbox: ")
        .unwrap_or(stderr.trim());
    Err(if detail.is_empty() {
        format!("the sandbox probe failed ({})", output.status)
    } else {
        format!("the sandbox probe failed: {detail}")
    })
}

/// Run in the probe child after `enforce`: the writable directory accepts a
/// file, its parent refuses one, and an inet socket is refused.
fn probe_checks(dir: &Path, writable: &[OsString]) -> Result<(), String> {
    let allowed = writable
        .first()
        .map(|path| Path::new(path).join("allowed"))
        .ok_or("--probe needs a --write path")?;
    std::fs::write(&allowed, b"")
        .map_err(|err| format!("writing {} was refused: {err}", allowed.display()))?;
    let denied = dir.join("denied");
    match std::fs::write(&denied, b"") {
        Err(err) if err.kind() == std::io::ErrorKind::PermissionDenied => {}
        Err(err) => return Err(format!("writing {}: {err}", denied.display())),
        Ok(()) => return Err(format!("writing {} was allowed", denied.display())),
    }
    // SAFETY: socket takes no pointers; a returned descriptor is closed below.
    let fd = unsafe { libc::socket(libc::AF_INET, libc::SOCK_STREAM, 0) };
    if fd >= 0 {
        // SAFETY: fd was just returned by socket and is owned here.
        drop(unsafe { OwnedFd::from_raw_fd(fd) });
        return Err("an inet socket was allowed".to_string());
    }
    Ok(())
}

/// The filesystem rights the ruleset handles. With `network`, connecting to
/// UNIX sockets is left alone, as the seccomp filter leaves `AF_UNIX` alone.
fn handled_fs(abi: u32, network: bool) -> u64 {
    let mut rights = FS_WRITE_FILE
        | FS_REMOVE_DIR
        | FS_REMOVE_FILE
        | FS_MAKE_CHAR
        | FS_MAKE_DIR
        | FS_MAKE_REG
        | FS_MAKE_SOCK
        | FS_MAKE_FIFO
        | FS_MAKE_BLOCK
        | FS_MAKE_SYM;
    if abi >= 2 {
        rights |= FS_REFER;
    }
    if abi >= 3 {
        rights |= FS_TRUNCATE;
    }
    if abi >= 9 && !network {
        rights |= FS_RESOLVE_UNIX;
    }
    rights
}

fn handled_net(abi: u32, network: bool) -> u64 {
    if network {
        return 0;
    }
    let mut rights = 0;
    if abi >= 4 {
        rights |= NET_BIND_TCP | NET_CONNECT_TCP;
    }
    if abi >= 10 {
        rights |= NET_BIND_UDP | NET_CONNECT_SEND_UDP;
    }
    rights
}

/// Signals stay scoped either way; abstract UNIX sockets only without `network`.
fn scoped(abi: u32, network: bool) -> u64 {
    match (abi >= 6, network) {
        (false, _) => 0,
        (true, false) => SCOPE_ABSTRACT_UNIX_SOCKET | SCOPE_SIGNAL,
        (true, true) => SCOPE_SIGNAL,
    }
}

fn errno(what: &str) -> String {
    format!("{what}: {}", std::io::Error::last_os_error())
}

fn c_path(path: &Path) -> Result<CString, String> {
    CString::new(path.as_os_str().as_bytes())
        .map_err(|_| format!("{}: path contains a NUL byte", path.display()))
}

/// The kernel's `struct open_how` for `openat2` (libc's is non-exhaustive).
#[repr(C)]
struct OpenHow {
    flags: u64,
    mode: u64,
    resolve: u64,
}

/// How `allow_path` resolves its path.
#[derive(Clone, Copy, PartialEq)]
enum Resolve {
    /// A system path such as `/dev/shm`, which may be a symlink.
    Follow,
    /// A canonical path hk checked before launching: one that resolves
    /// through a symlink was swapped since, so it is refused.
    Checked,
}

/// Grant `rights` beneath `path`. A missing path is an error unless
/// `optional`, and rights that only apply to directories are dropped for a
/// file.
fn allow_path(
    ruleset: &OwnedFd,
    path: &Path,
    rights: u64,
    handled: u64,
    optional: bool,
    resolve: Resolve,
) -> Result<(), String> {
    let c = c_path(path)?;
    let fd = match resolve {
        // SAFETY: `c` is a valid NUL-terminated path.
        Resolve::Follow => unsafe { libc::open(c.as_ptr(), libc::O_PATH | libc::O_CLOEXEC) },
        Resolve::Checked => {
            // hk checked this canonical path, but a process left behind by
            // another sandboxed command that can write to one of its parents
            // could since have replaced a component with a symlink to the
            // work tree. A canonical path has no symlinks, so refuse any.
            if !path.is_absolute() {
                return Err(format!("{}: the path is not absolute", path.display()));
            }
            let how = OpenHow {
                flags: (libc::O_PATH | libc::O_CLOEXEC) as u64,
                mode: 0,
                resolve: libc::RESOLVE_NO_SYMLINKS,
            };
            // SAFETY: `c` is a valid NUL-terminated path and `how` outlives
            // the call with the size passed.
            let ret = unsafe {
                libc::syscall(
                    libc::SYS_openat2,
                    libc::AT_FDCWD,
                    c.as_ptr(),
                    &how as *const OpenHow,
                    std::mem::size_of::<OpenHow>(),
                )
            };
            if ret < 0 {
                let err = std::io::Error::last_os_error();
                return Err(match err.raw_os_error() {
                    Some(libc::ELOOP) => format!(
                        "{}: the path now resolves through a symlink, so it changed after hk \
                         checked it",
                        path.display()
                    ),
                    Some(libc::ENOSYS) => format!(
                        "{}: openat2 is not available (it needs Linux 5.6, and a container's \
                         seccomp profile may refuse it): {err}",
                        path.display()
                    ),
                    _ => format!("{}: {err}", path.display()),
                });
            }
            ret as i32
        }
    };
    if fd < 0 {
        let err = std::io::Error::last_os_error();
        if optional && err.kind() == std::io::ErrorKind::NotFound {
            return Ok(());
        }
        return Err(format!("{}: {err}", path.display()));
    }
    // SAFETY: `open` returned a new descriptor that nothing else owns.
    let fd = unsafe { OwnedFd::from_raw_fd(fd) };
    // SAFETY: `stat` is plain data and `fstat` fills it.
    let mut stat: libc::stat = unsafe { std::mem::zeroed() };
    if unsafe { libc::fstat(fd.as_raw_fd(), &mut stat) } < 0 {
        return Err(errno(&path.display().to_string()));
    }
    let is_dir = stat.st_mode & libc::S_IFMT == libc::S_IFDIR;
    let mut allowed = rights & handled;
    if !is_dir {
        allowed &= FILE_WRITE_RIGHTS;
    }
    if allowed == 0 {
        return Ok(());
    }
    let attr = PathBeneathAttr {
        allowed_access: allowed,
        parent_fd: fd.as_raw_fd(),
    };
    // SAFETY: `attr` outlives the call and matches the kernel's layout.
    let ret = unsafe {
        libc::syscall(
            libc::SYS_landlock_add_rule,
            ruleset.as_raw_fd(),
            RULE_PATH_BENEATH,
            &attr as *const PathBeneathAttr,
            0u32,
        )
    };
    if ret < 0 {
        return Err(errno(&format!("cannot allow writes to {}", path.display())));
    }
    Ok(())
}

/// Restrict this process, and everything it starts, to `writable` and (when
/// `network` is false) no network.
pub(crate) fn enforce(writable: &[OsString], network: bool) -> Result<(), String> {
    let arch = seccomp_arch()
        .ok_or_else(|| format!("the sandbox does not support {}", std::env::consts::ARCH))?;
    let abi = abi()?;
    if abi < MIN_ABI {
        return Err(format!(
            "the kernel's Landlock ABI is {abi}; hk needs ABI {MIN_ABI} (Linux 6.2) or newer"
        ));
    }
    let handled = handled_fs(abi, network);
    let attr = RulesetAttr {
        handled_access_fs: handled,
        handled_access_net: handled_net(abi, network),
        scoped: scoped(abi, network),
    };
    // Pass only the fields this ABI knows: an older kernel rejects a larger
    // struct with nonzero fields it does not understand.
    let size = if abi >= 6 {
        24
    } else if abi >= 4 {
        16
    } else {
        8
    };
    // SAFETY: `attr` outlives the call and its first `size` bytes match the
    // kernel's `landlock_ruleset_attr`.
    let ruleset = unsafe {
        libc::syscall(
            libc::SYS_landlock_create_ruleset,
            &attr as *const RulesetAttr,
            size as usize,
            0u32,
        )
    };
    if ruleset < 0 {
        return Err(errno("cannot create the Landlock ruleset"));
    }
    // SAFETY: the syscall returned a new descriptor that nothing else owns.
    let ruleset = unsafe { OwnedFd::from_raw_fd(ruleset as i32) };

    for path in writable {
        allow_path(
            &ruleset,
            Path::new(path),
            handled,
            handled,
            false,
            Resolve::Checked,
        )?;
    }
    // Writing to these devices does not touch any file. `/dev/pts` holds the
    // terminals a step may write to; nothing can be created there.
    for device in [
        "/dev/null",
        "/dev/zero",
        "/dev/full",
        "/dev/random",
        "/dev/urandom",
        "/dev/tty",
        "/dev/pts",
    ] {
        allow_path(
            &ruleset,
            Path::new(device),
            FILE_WRITE_RIGHTS,
            handled,
            true,
            Resolve::Follow,
        )?;
    }
    // POSIX shared memory and semaphores (Python's multiprocessing) live here.
    allow_path(
        &ruleset,
        Path::new(SHM),
        handled,
        handled,
        true,
        Resolve::Follow,
    )?;

    // SAFETY: PR_SET_NO_NEW_PRIVS takes integer arguments only.
    if unsafe { libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) } < 0 {
        return Err(errno("cannot set no_new_privs"));
    }
    // SAFETY: `ruleset` is a Landlock ruleset descriptor.
    if unsafe { libc::syscall(libc::SYS_landlock_restrict_self, ruleset.as_raw_fd(), 0u32) } < 0 {
        return Err(errno("cannot enforce the Landlock ruleset"));
    }
    drop(ruleset);

    let filter = seccomp_filter(arch, network);
    let prog = libc::sock_fprog {
        len: filter.len() as libc::c_ushort,
        filter: filter.as_ptr() as *mut libc::sock_filter,
    };
    // SAFETY: `prog` points at `filter`, which outlives the call; the kernel
    // copies the program.
    if unsafe {
        libc::prctl(
            libc::PR_SET_SECCOMP,
            libc::SECCOMP_MODE_FILTER as libc::c_ulong,
            &prog as *const libc::sock_fprog,
            0,
            0,
        )
    } < 0
    {
        return Err(errno("cannot install the seccomp filter"));
    }
    Ok(())
}

/// `AUDIT_ARCH_*` of this build, which the filter requires of every syscall.
fn seccomp_arch() -> Option<u32> {
    if cfg!(target_arch = "x86_64") {
        Some(0xC000_003E)
    } else if cfg!(target_arch = "aarch64") {
        Some(0xC000_00B7)
    } else if cfg!(target_arch = "riscv64") {
        Some(0xC000_00F3)
    } else {
        None
    }
}

const SECCOMP_RET_KILL_PROCESS: u32 = 0x8000_0000;
const SECCOMP_RET_ERRNO: u32 = 0x0005_0000;
const SECCOMP_RET_ALLOW: u32 = 0x7fff_0000;

// Classic BPF opcodes: class | size/operation | mode/source.
const BPF_LD: u16 = 0x00;
const BPF_JMP: u16 = 0x05;
const BPF_RET: u16 = 0x06;
const BPF_W: u16 = 0x00;
const BPF_ABS: u16 = 0x20;
const BPF_JEQ: u16 = 0x10;
const BPF_JGE: u16 = 0x30;
const BPF_K: u16 = 0x00;
const BPF_LD_W_ABS: u16 = BPF_LD | BPF_W | BPF_ABS;
const BPF_JEQ_K: u16 = BPF_JMP | BPF_JEQ | BPF_K;
const BPF_JGE_K: u16 = BPF_JMP | BPF_JGE | BPF_K;
const BPF_RET_K: u16 = BPF_RET | BPF_K;

/// Offsets in `struct seccomp_data`.
const DATA_NR: u32 = 0;
const DATA_ARCH: u32 = 4;
/// The low 32 bits of syscall argument `n` (little-endian). The kernel reads
/// `socket`'s domain and `ioctl`'s request as 32-bit values, so the high bits
/// cannot be used to slip past a comparison.
const fn data_arg_low(n: u32) -> u32 {
    16 + 8 * n
}

const X32_SYSCALL_BIT: u32 = 0x4000_0000;

fn stmt(code: u16, k: u32) -> libc::sock_filter {
    libc::sock_filter {
        code,
        jt: 0,
        jf: 0,
        k,
    }
}

fn jump(code: u16, k: u32, jt: u8, jf: u8) -> libc::sock_filter {
    libc::sock_filter { code, jt, jf, k }
}

/// `if A == k { return ret }`
fn return_if(k: u32, ret: u32) -> [libc::sock_filter; 2] {
    [jump(BPF_JEQ_K, k, 0, 1), stmt(BPF_RET_K, ret)]
}

/// `if A == nr { body }`, where `body` ends in a return on every path.
fn block_if(nr: u32, body: Vec<libc::sock_filter>) -> Vec<libc::sock_filter> {
    let mut out = vec![jump(BPF_JEQ_K, nr, 0, body.len() as u8)];
    out.extend(body);
    out
}

fn seccomp_filter(arch: u32, network: bool) -> Vec<libc::sock_filter> {
    let deny = |errno: i32| SECCOMP_RET_ERRNO | (errno as u32 & 0xffff);
    let mut f = vec![
        stmt(BPF_LD_W_ABS, DATA_ARCH),
        // A syscall made through another ABI (32-bit x86 on x86_64) has other
        // numbers; it is not allowed at all.
        jump(BPF_JEQ_K, arch, 1, 0),
        stmt(BPF_RET_K, SECCOMP_RET_KILL_PROCESS),
        stmt(BPF_LD_W_ABS, DATA_NR),
    ];
    if cfg!(target_arch = "x86_64") {
        // x32 syscalls share the x86_64 arch value with this bit set.
        f.push(jump(BPF_JGE_K, X32_SYSCALL_BIT, 0, 1));
        f.push(stmt(BPF_RET_K, deny(libc::ENOSYS)));
    }

    let mut socket = vec![stmt(BPF_LD_W_ABS, data_arg_low(0))];
    let mut allowed_families = vec![libc::AF_NETLINK];
    if network {
        // With network access the command may reach other processes anyway
        // (over localhost), so UNIX sockets are allowed too: go-plugin
        // (tflint, terraform) and language servers rely on them.
        allowed_families.extend([libc::AF_INET, libc::AF_INET6, libc::AF_UNIX]);
    }
    for family in allowed_families {
        socket.extend(return_if(family as u32, SECCOMP_RET_ALLOW));
    }
    socket.push(stmt(BPF_RET_K, deny(libc::EACCES)));
    f.extend(block_if(libc::SYS_socket as u32, socket));

    let mut ioctl = vec![stmt(BPF_LD_W_ABS, data_arg_low(1))];
    ioctl.extend(return_if(libc::TIOCSTI as u32, deny(libc::EPERM)));
    ioctl.extend(return_if(libc::TIOCLINUX as u32, deny(libc::EPERM)));
    ioctl.push(stmt(BPF_RET_K, SECCOMP_RET_ALLOW));
    f.extend(block_if(libc::SYS_ioctl as u32, ioctl));

    // ENOSYS: callers such as libuv treat it as "no io_uring" and fall back.
    f.extend(return_if(
        libc::SYS_io_uring_setup as u32,
        deny(libc::ENOSYS),
    ));
    f.push(stmt(BPF_RET_K, SECCOMP_RET_ALLOW));
    f
}

/// Entry point of `hk __sandbox-exec [--write PATH]... [--network] -- PROGRAM [ARGS]...`.
///
/// Runs before hk sets anything else up, while the process has one thread:
/// Landlock and `PR_SET_SECCOMP` apply to the calling thread, and `execve`
/// then replaces the whole process.
pub(crate) fn exec_main(args: &[OsString]) -> ! {
    let mut writable = Vec::new();
    let mut network = false;
    let mut probe_dir = None;
    let mut iter = args.iter();
    let command: Vec<&OsString> = loop {
        match iter.next().map(|arg| arg.as_os_str()) {
            Some(arg) if arg == OsStr::new("--write") => match iter.next() {
                Some(path) => writable.push(path.clone()),
                None => launcher_error(125, "--write needs a path"),
            },
            Some(arg) if arg == OsStr::new("--network") => network = true,
            // `support()`'s check, in place of a command.
            Some(arg) if arg == OsStr::new("--probe") => match iter.next() {
                Some(dir) => probe_dir = Some(dir),
                None => launcher_error(125, "--probe needs a directory"),
            },
            Some(arg) if arg == OsStr::new("--") => break iter.collect(),
            Some(arg) => launcher_error(125, &format!("unexpected argument {arg:?}")),
            None if probe_dir.is_some() => break Vec::new(),
            None => launcher_error(125, "missing `--` and a command"),
        }
    };
    if let Some(dir) = probe_dir {
        if let Err(err) = enforce(&writable, network) {
            launcher_error(126, &format!("cannot enforce the sandbox: {err}"));
        }
        match probe_checks(Path::new(dir), &writable) {
            Ok(()) => std::process::exit(0),
            Err(err) => launcher_error(126, &format!("the sandbox does not hold: {err}")),
        }
    }
    let Some((program, rest)) = command.split_first() else {
        launcher_error(125, "missing command");
    };
    if let Err(err) = enforce(&writable, network) {
        launcher_error(126, &format!("cannot enforce the sandbox: {err}"));
    }
    use std::os::unix::process::CommandExt;
    let err = std::process::Command::new(program).args(rest).exec();
    let program = program.to_string_lossy();
    match err.kind() {
        // The message and status a shell gives, which hk reports as a missing tool.
        std::io::ErrorKind::NotFound => launcher_error(127, &format!("{program}: not found")),
        _ => launcher_error(126, &format!("{program}: {err}")),
    }
}

fn launcher_error(code: i32, message: &str) -> ! {
    eprintln!("hk: sandbox: {message}");
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handled_rights_follow_the_abi() {
        assert_eq!(handled_fs(1, false) & (FS_REFER | FS_TRUNCATE), 0);
        assert_ne!(handled_fs(3, false) & FS_TRUNCATE, 0);
        assert_eq!(handled_fs(8, false) & FS_RESOLVE_UNIX, 0);
        assert_ne!(handled_fs(9, false) & FS_RESOLVE_UNIX, 0);
        assert_eq!(handled_fs(9, true) & FS_RESOLVE_UNIX, 0);
        assert_eq!(handled_net(3, false), 0);
        assert_eq!(handled_net(4, false), NET_BIND_TCP | NET_CONNECT_TCP);
        assert_eq!(handled_net(10, true), 0);
        assert_eq!(scoped(5, false), 0);
        assert_eq!(scoped(6, false), SCOPE_ABSTRACT_UNIX_SOCKET | SCOPE_SIGNAL);
        assert_eq!(scoped(6, true), SCOPE_SIGNAL);
    }

    #[test]
    fn every_filter_path_ends_in_a_return() {
        for network in [false, true] {
            let filter = seccomp_filter(0xC000_003E, network);
            assert_eq!(filter.last().unwrap().code, BPF_RET_K);
            for (i, insn) in filter.iter().enumerate() {
                if insn.code & 0x07 == 0x05 {
                    let target = i + 1 + insn.jt.max(insn.jf) as usize;
                    assert!(target < filter.len(), "jump past the end at {i}");
                }
            }
        }
    }
}
