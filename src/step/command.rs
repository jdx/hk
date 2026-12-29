use ensembler::CmdLineRunner;
use std::path::Path;

use crate::Result;

pub(crate) fn argv_runner(
    argv: &[String],
    cwd: &Path,
    path: Option<&str>,
    pathext: Option<&str>,
) -> Result<CmdLineRunner> {
    #[cfg(windows)]
    if let Some(program) = resolve_batch_file(&argv[0], cwd, path, pathext, true) {
        return batch_runner(&program, &argv[1..]);
    }

    let _ = (cwd, path, pathext);
    Ok(CmdLineRunner::new_direct(&argv[0]).args(&argv[1..]))
}

/// `argv_runner` for the `hk util` wrappers, which start their tool with
/// `std::process`. It also finds a `.cmd` or `.bat` shim on Windows, but, like
/// `std::process`, never looks up a bare name in the working directory, where the
/// checkout could stand in for the tool.
pub(crate) fn argv_std_command(argv: &[String], cwd: &Path) -> Result<std::process::Command> {
    #[cfg(windows)]
    if let Some(program) = resolve_batch_file(&argv[0], cwd, None, None, false) {
        use std::os::windows::process::CommandExt;

        reject_batch_newlines(&program, &argv[1..])?;
        let mut command = std::process::Command::new(comspec());
        // `/q` turns echo off: a batch file without `@echo off` would
        // otherwise print its own commands into the output a wrapper reads.
        command
            .args(["/d", "/q", "/s", "/c"])
            .raw_arg(batch_command_line(&program, &argv[1..]));
        return Ok(command);
    }
    // Not on `PATH`. `std::process` would search it again for a name that has
    // its extension, this time including the entries skipped above.
    #[cfg(windows)]
    if is_bare_batch_name(&argv[0]) {
        return Err(std::io::Error::from(std::io::ErrorKind::NotFound).into());
    }

    let _ = cwd;
    let mut command = std::process::Command::new(&argv[0]);
    command.args(&argv[1..]);
    Ok(command)
}

/// Whether `program` is a batch file named without a directory.
#[cfg_attr(not(windows), allow(dead_code))]
fn is_bare_batch_name(program: &str) -> bool {
    let program = Path::new(program);
    is_batch_file(program) && program.components().count() == 1
}

/// The `cmd.exe` that runs batch files.
#[cfg_attr(not(windows), allow(dead_code))]
fn comspec() -> std::ffi::OsString {
    std::env::var_os("COMSPEC").unwrap_or_else(|| "cmd.exe".into())
}

#[cfg_attr(not(windows), allow(dead_code))]
fn resolve_batch_file(
    program: &str,
    cwd: &Path,
    path: Option<&str>,
    pathext: Option<&str>,
    search_cwd: bool,
) -> Option<std::path::PathBuf> {
    resolve_program(program, cwd, path, pathext, search_cwd)
        .filter(|program| is_batch_file(program))
}

/// The file `program` resolves to the way `cmd.exe` would find it: the working
/// directory, then `PATH`, trying each `PATHEXT` extension. Without
/// `search_cwd`, a bare name is looked up in `PATH` only.
#[cfg_attr(not(windows), allow(dead_code))]
fn resolve_program(
    program: &str,
    cwd: &Path,
    path: Option<&str>,
    pathext: Option<&str>,
    search_cwd: bool,
) -> Option<std::path::PathBuf> {
    use std::ffi::OsStr;
    use std::path::{Component, MAIN_SEPARATOR, PathBuf};

    let program_path = Path::new(program);
    let has_dir =
        program_path.is_absolute() || program.contains('/') || program.contains(MAIN_SEPARATOR);
    let dirs: Vec<PathBuf> = if has_dir {
        vec![cwd.to_path_buf()]
    } else {
        search_cwd
            .then(|| cwd.to_path_buf())
            .into_iter()
            .chain(
                std::env::split_paths(
                    &path
                        .map(OsStr::new)
                        .map(ToOwned::to_owned)
                        .or_else(|| std::env::var_os("PATH"))
                        .unwrap_or_default(),
                )
                // `.` and an empty entry, as a trailing separator leaves, name
                // the working directory too.
                .filter(|dir| {
                    search_cwd || !dir.components().all(|part| part == Component::CurDir)
                }),
            )
            .map(|dir| {
                if dir.is_absolute() {
                    dir
                } else {
                    cwd.join(dir)
                }
            })
            .collect()
    };

    if program_path.extension().is_some() {
        let candidate = if program_path.is_absolute() {
            program_path.to_path_buf()
        } else if has_dir {
            cwd.join(program_path)
        } else {
            dirs.iter()
                .map(|dir| dir.join(program_path))
                .find(|candidate| candidate.is_file())?
        };
        return Some(candidate);
    }

    let extensions = pathext
        .map(str::to_owned)
        .or_else(|| std::env::var("PATHEXT").ok())
        .unwrap_or_else(|| ".COM;.EXE;.BAT;.CMD".to_string());
    for dir in dirs {
        let base = if program_path.is_absolute() {
            program_path.to_path_buf()
        } else {
            dir.join(program_path)
        };
        for extension in extensions
            .split(';')
            .filter(|extension| !extension.is_empty())
        {
            let candidate = PathBuf::from(format!("{}{}", base.display(), extension));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

#[cfg_attr(not(windows), allow(dead_code))]
fn has_exe_extension(program: &str) -> bool {
    let program = program.to_ascii_lowercase();
    program.ends_with(".exe") || program.ends_with(".com")
}

/// Whether `program` names a JavaScript package manager whose exec runs a
/// `node_modules\.bin` shim, whatever form it is installed in (`pnpm`,
/// `pnpm.exe`, `C:\...\pnpm.cmd`).
#[cfg_attr(not(windows), allow(dead_code))]
fn is_package_launcher(program: &str) -> bool {
    const LAUNCHERS: &[&str] = &["npm", "npx", "pnpm", "pnpx", "yarn"];
    let name = program.rsplit(['/', '\\']).next().unwrap_or(program);
    let name = name.to_ascii_lowercase();
    let stem = [".exe", ".com", ".cmd", ".bat"]
        .iter()
        .find_map(|extension| name.strip_suffix(extension))
        .unwrap_or(&name);
    LAUNCHERS.contains(&stem)
}

#[cfg_attr(not(windows), allow(dead_code))]
fn is_batch_file(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("cmd") || extension.eq_ignore_ascii_case("bat")
        })
}

/// Build the command line `cmd.exe /d /s /c` receives for a batch file: the
/// program and every argument caret-escaped (twice for npm shims), wrapped in
/// the outer quotes `/s` strips.
fn batch_command_line(program: &Path, args: &[String]) -> String {
    let program = program.to_string_lossy().replace('/', "\\");
    let normalized = program.to_ascii_lowercase();
    // npm shims forward `%*` through a second cmd.exe parse, so metacharacters
    // need one additional escape pass to arrive as literal argv values.
    let double_escape = normalized.contains("\\node_modules\\.bin\\");
    let mut command = escape_cmd_meta(&program);
    for arg in args {
        command.push(' ');
        command.push_str(&escape_cmd_arg(arg, double_escape));
    }
    format!("\"{command}\"")
}

/// Length, in UTF-16 units (what cmd.exe's command-line limit counts), of the
/// command line hk hands to `cmd.exe` when `argv[0]` resolves to a `.cmd` or
/// `.bat` file. `None` when it runs as a plain executable, whose argv goes to
/// `CreateProcess` unchanged.
///
/// When `argv[0]` is not found at all and `assume_unresolved_shim` is set, it
/// is sized as the worst case, an npm shim: the runner may find it on a `PATH`
/// that is only known once the step runs.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn batch_command_line_len(
    argv: &[String],
    cwd: &Path,
    path: Option<&str>,
    pathext: Option<&str>,
    assume_unresolved_shim: bool,
) -> Option<usize> {
    // A package manager's exec (`pnpm exec`, `npx`, `yarn exec`) runs as a
    // native executable but hands the rest of the line to the tool's
    // `node_modules\.bin` shim through `cmd.exe`, so the files end up on a
    // cmd.exe line all the same. Size that line as an npm shim's.
    if argv.len() > 1 && is_package_launcher(&argv[0]) {
        let shim = cwd.join("node_modules\\.bin").join(format!(
            "{}.cmd",
            Path::new(&argv[0])
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
        ));
        return Some(batch_command_line(&shim, &argv[1..]).encode_utf16().count());
    }
    let program = match resolve_program(argv.first()?, cwd, path, pathext, true) {
        Some(program) if is_batch_file(&program) => program,
        Some(_) => return None,
        // A program named with an executable extension is not a shim.
        None if assume_unresolved_shim && !has_exe_extension(&argv[0]) => {
            std::path::PathBuf::from(format!(
                "{}.cmd",
                cwd.join("node_modules\\.bin").join(&argv[0]).display()
            ))
        }
        None => return None,
    };
    Some(
        batch_command_line(&program, &argv[1..])
            .encode_utf16()
            .count(),
    )
}

#[cfg_attr(not(windows), allow(dead_code))]
fn batch_runner(program: &Path, args: &[String]) -> Result<CmdLineRunner> {
    reject_batch_newlines(program, args)?;
    let command_line = batch_command_line(program, args);
    Ok(CmdLineRunner::new_direct(comspec())
        .args(["/d", "/s", "/c"])
        .raw_arg(command_line))
}

#[cfg_attr(not(windows), allow(dead_code))]
fn reject_batch_newlines(program: &Path, args: &[String]) -> Result<()> {
    let contains_newline = |value: &str| value.contains('\r') || value.contains('\n');
    if contains_newline(&program.to_string_lossy()) {
        jdx_err::bail!("Windows batch command path contains a newline");
    }
    if let Some(index) = args.iter().position(|arg| contains_newline(arg)) {
        jdx_err::bail!(
            "Windows batch command argument {} contains a newline",
            index + 1
        );
    }
    Ok(())
}

#[cfg_attr(not(windows), allow(dead_code))]
fn escape_cmd_arg(arg: &str, double_escape_meta: bool) -> String {
    // Match the quoting strategy used by cross-spawn: first apply Windows argv
    // backslash/quote rules, then protect cmd.exe metacharacters with carets.
    let mut escaped = String::with_capacity(arg.len() + 2);
    escaped.push('"');
    let mut backslashes = 0;
    for character in arg.chars() {
        if character == '\\' {
            backslashes += 1;
            continue;
        }
        if character == '"' {
            escaped.extend(std::iter::repeat_n('\\', backslashes * 2 + 1));
        } else {
            escaped.extend(std::iter::repeat_n('\\', backslashes));
        }
        backslashes = 0;
        escaped.push(character);
    }
    escaped.extend(std::iter::repeat_n('\\', backslashes * 2));
    escaped.push('"');
    let escaped = escape_cmd_meta(&escaped);
    if double_escape_meta {
        escape_cmd_meta(&escaped)
    } else {
        escaped
    }
}

#[cfg_attr(not(windows), allow(dead_code))]
fn escape_cmd_meta(value: &str) -> String {
    const META: &str = "()[]%!^\"`<>&|;, *?";
    let mut escaped = String::with_capacity(value.len());
    for character in value.chars() {
        if META.contains(character) {
            escaped.push('^');
        }
        escaped.push(character);
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_batch_file_without_a_directory_is_a_bare_batch_name() {
        for program in ["gitleaks.cmd", "gitleaks.BAT"] {
            assert!(is_bare_batch_name(program), "{program}");
        }
        for program in [
            "gitleaks",
            "gitleaks.exe",
            "./gitleaks.cmd",
            "bin/gitleaks.cmd",
        ] {
            assert!(!is_bare_batch_name(program), "{program}");
        }
    }

    #[test]
    fn a_bare_name_can_be_kept_out_of_the_working_directory() {
        let checkout = tempfile::tempdir().unwrap();
        std::fs::write(checkout.path().join("tool.cmd"), "@echo off\r\n").unwrap();
        // Each of these entries would otherwise stand for the working directory.
        let path = std::env::join_paths(["", ".", "./", "no-such-dir"]).unwrap();
        let find = |program: &str, search_cwd| {
            resolve_batch_file(
                program,
                checkout.path(),
                path.to_str(),
                Some(".cmd"),
                search_cwd,
            )
        };
        assert!(find("tool", true).is_some());
        assert_eq!(find("tool", false), None);
        assert_eq!(find("tool.cmd", false), None);
        // A path names the file, wherever it is.
        assert!(find("./tool.cmd", false).is_some());
    }

    #[test]
    fn escapes_cmd_shim_arguments() {
        assert_eq!(escape_cmd_arg("space value", false), "^\"space^ value^\"");
        assert_eq!(
            escape_cmd_arg("amp&percent%caret^", true),
            "^^^\"amp^^^&percent^^^%caret^^^^^^^\""
        );
    }

    #[test]
    fn measures_the_cmd_exe_line_of_a_batch_shim() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("node_modules").join(".bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("tool.cmd"), "@echo off\r\n").unwrap();
        let argv = vec![
            "tool".to_string(),
            "a.txt".to_string(),
            "b c.txt".to_string(),
        ];
        let path = bin.to_str().unwrap();

        let len =
            batch_command_line_len(&argv, dir.path(), Some(path), Some(".cmd"), false).unwrap();

        // npm shims get every metacharacter's caret doubled.
        let line = batch_command_line(&bin.join("tool.cmd"), &argv[1..]);
        assert_eq!(len, line.encode_utf16().count());
        assert!(line.contains("^^^\"a.txt^^^\""), "{line}");

        // A plain executable is not wrapped in cmd.exe.
        std::fs::write(bin.join("plain.exe"), "").unwrap();
        let argv = vec!["plain".to_string(), "a.txt".to_string()];
        assert_eq!(
            batch_command_line_len(&argv, dir.path(), Some(path), Some(".exe;.cmd"), true),
            None
        );

        // A program found nowhere may still be a shim on the runner's PATH.
        let argv = vec!["missing".to_string(), "a.txt".to_string()];
        assert_eq!(
            batch_command_line_len(&argv, dir.path(), Some(path), Some(".exe;.cmd"), false),
            None
        );
        let exe = vec!["missing.exe".to_string(), "a.txt".to_string()];
        assert_eq!(
            batch_command_line_len(&exe, dir.path(), Some(path), Some(".exe;.cmd"), true),
            None
        );
        assert!(
            batch_command_line_len(&argv, dir.path(), Some(path), Some(".exe;.cmd"), true).unwrap()
                > "a.txt".len()
        );
    }

    #[test]
    fn sizes_a_package_launcher_as_the_shim_it_runs() {
        let dir = tempfile::tempdir().unwrap();
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).unwrap();
        // mise installs pnpm on Windows as a native executable.
        std::fs::write(bin.join("pnpm.exe"), "").unwrap();
        let path = bin.to_str().unwrap();
        let argv: Vec<String> = ["pnpm", "exec", "--", "mytool", "--", "a.md", "b c.md"]
            .map(String::from)
            .to_vec();

        let len = batch_command_line_len(&argv, dir.path(), Some(path), Some(".exe;.cmd"), false)
            .unwrap();

        let shim = dir.path().join("node_modules\\.bin").join("pnpm.cmd");
        let line = batch_command_line(&shim, &argv[1..]);
        assert_eq!(len, line.encode_utf16().count());
        // Sized with the double escaping npm shims get.
        assert!(line.contains("^^^\"a.md^^^\""), "{line}");

        // The launcher alone passes no files to a shim.
        assert_eq!(
            batch_command_line_len(&argv[..1], dir.path(), Some(path), Some(".exe"), false),
            None
        );
    }

    #[test]
    fn recognizes_package_launchers() {
        for program in [
            "pnpm",
            "PNPM.EXE",
            "npx.cmd",
            "C:\\tools\\yarn.exe",
            "/usr/bin/npm",
            "pnpx",
        ] {
            assert!(is_package_launcher(program), "{program}");
        }
        for program in ["node", "pnpm-lint", "mypnpm.exe", "bin/tool.cmd"] {
            assert!(!is_package_launcher(program), "{program}");
        }
    }

    #[test]
    fn rejects_newlines_in_batch_commands() {
        let args = vec!["safe".to_string(), "unsafe\ncommand".to_string()];
        let error = reject_batch_newlines(Path::new("tool.cmd"), &args)
            .expect_err("newline should be rejected");
        assert_eq!(
            error.to_string(),
            "Windows batch command argument 2 contains a newline"
        );

        let error = reject_batch_newlines(Path::new("unsafe\rtool.cmd"), &[])
            .expect_err("newline should be rejected");
        assert_eq!(
            error.to_string(),
            "Windows batch command path contains a newline"
        );
    }
}
