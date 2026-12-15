//! macOS enforcement: a Seatbelt profile applied with `/usr/bin/sandbox-exec`.
//!
//! The sandbox is inherited by every process the step starts, at any depth.
//! Seatbelt's `file-write*` covers creating, writing, truncating, renaming and
//! deleting files as well as changing their mode, owner, flags, timestamps
//! and extended attributes.
//!
//! Beyond file writes, the profile closes the ways a sandboxed process could
//! get a process outside the sandbox to write for it: Apple events (to
//! Terminal, for instance), Mach services (launchd jobs, LaunchServices'
//! `open`), signals, and (without network access) UNIX domain sockets.

use std::ffi::OsString;
use std::path::Path;

pub(crate) const SANDBOX_EXEC: &str = "/usr/bin/sandbox-exec";

/// Mach services a command-line tool may need that cannot start a process
/// or change a file on the step's behalf.
const MACH_SERVICES: &[&str] = &[
    // User and group lookups (getpwuid, getgrgid).
    "com.apple.system.opendirectoryd.libinfo",
    "com.apple.system.opendirectoryd.membership",
    "com.apple.system.DirectoryService.libinfo_v1",
    // Logging and notifications that libSystem uses.
    "com.apple.system.logger",
    "com.apple.logd",
    "com.apple.diagnosticd",
    "com.apple.system.notification_center",
    // Preferences that Foundation reads.
    "com.apple.cfprefsd.daemon",
    "com.apple.cfprefsd.agent",
    // Code signature and certificate checks.
    "com.apple.SecurityServer",
    "com.apple.trustd.agent",
    "com.apple.ocspd",
    // Time zone and power state.
    "com.apple.timed",
    "com.apple.PowerManagement.control",
];

/// Mach services a command with `sandbox_network` also needs.
const NETWORK_MACH_SERVICES: &[&str] = &[
    "com.apple.dnssd.service",
    "com.apple.SystemConfiguration.configd",
    "com.apple.TrustEvaluationAgent",
];

/// Whether `sandbox-exec` is present and applies a profile.
pub(crate) fn support() -> Result<String, String> {
    if !Path::new(SANDBOX_EXEC).exists() {
        return Err(format!("{SANDBOX_EXEC} is missing"));
    }
    let out = std::process::Command::new(SANDBOX_EXEC)
        .args([
            "-p",
            &profile(0, false),
            "-D",
            "TMP=/private/tmp",
            "--",
            "/usr/bin/true",
        ])
        .output()
        .map_err(|err| format!("cannot run {SANDBOX_EXEC}: {err}"))?;
    if !out.status.success() {
        return Err(format!(
            "{SANDBOX_EXEC} cannot apply hk's profile: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(format!("Seatbelt ({SANDBOX_EXEC})"))
}

/// The profile for a command with `writable` extra paths, which it receives
/// as the parameters `W0`, `W1`, ... beside its temp directory, `TMP`.
pub(crate) fn profile(writable: usize, network: bool) -> String {
    let mut p = String::from(
        "(version 1)\n\
         (allow default)\n\
         (deny file-write*)\n\
         (allow file-write*\n  (subpath (param \"TMP\"))",
    );
    for i in 0..writable {
        p.push_str(&format!("\n  (subpath (param \"W{i}\"))"));
    }
    p.push_str(")\n");
    // cfprefsd writes preferences for its clients, so file-write* does not
    // cover them. Reads still go through it.
    p.push_str("(deny user-preference-write)\n");
    // Devices a step writes to without touching a file.
    p.push_str(
        "(allow file-write-data file-ioctl\n  \
         (literal \"/dev/null\")\n  \
         (literal \"/dev/zero\")\n  \
         (literal \"/dev/tty\")\n  \
         (literal \"/dev/dtracehelper\")\n  \
         (regex #\"^/dev/ttys[0-9]+$\")\n  \
         (regex #\"^/dev/fd/[0-9]+$\"))\n",
    );
    // Signals only to processes in the same sandbox, such as the step's own children.
    p.push_str("(deny signal)\n(allow signal (target same-sandbox))\n");
    p.push_str("(deny appleevent-send)\n(deny mach-lookup)\n(allow mach-lookup");
    for service in MACH_SERVICES {
        p.push_str(&format!("\n  (global-name \"{service}\")"));
    }
    p.push_str(")\n");
    if network {
        // Name resolution and certificate checks go through these services.
        // The network itself, UNIX sockets included, stays open.
        p.push_str("(allow mach-lookup");
        for service in NETWORK_MACH_SERVICES {
            p.push_str(&format!("\n  (global-name \"{service}\")"));
        }
        p.push_str(")\n");
    } else {
        p.push_str("(deny network*)\n");
    }
    p
}

/// `sandbox-exec` arguments that run `program` with `args` under the profile.
pub(crate) fn argv(
    tmp: &Path,
    writable: &[std::path::PathBuf],
    network: bool,
    program: &OsString,
    args: &[OsString],
) -> Vec<OsString> {
    let mut argv: Vec<OsString> = vec!["-p".into(), profile(writable.len(), network).into()];
    let mut param = |name: String, path: &Path| {
        let mut def = OsString::from(format!("{name}="));
        def.push(path.as_os_str());
        argv.push("-D".into());
        argv.push(def);
    };
    param("TMP".into(), tmp);
    for (i, path) in writable.iter().enumerate() {
        param(format!("W{i}"), path);
    }
    argv.push("--".into());
    argv.push(program.clone());
    argv.extend(args.iter().cloned());
    argv
}
