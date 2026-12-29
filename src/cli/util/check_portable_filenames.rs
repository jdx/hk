use crate::Result;
use std::collections::BTreeMap;
use std::path::{Component, PathBuf};

#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
pub struct CheckPortableFilenames {
    /// Files to check for names that are not portable across Windows, macOS and Linux
    #[usage(arg, required)]
    pub files: Vec<PathBuf>,
}

impl CheckPortableFilenames {
    pub async fn run(&self) -> Result<()> {
        let problems = find_problems(&self.files);
        if problems.is_empty() {
            return Ok(());
        }
        for (path, reasons) in &problems {
            for reason in reasons {
                println!("{}: {reason}", display(&path.to_string_lossy()));
            }
        }
        Err(jdx_err::err!("Non-portable filenames found"))
    }
}

/// Every offending path, mapped to why it can't be checked out everywhere.
///
/// A path is reported at the component that breaks, so a directory named `aux` is reported
/// once as `aux` rather than once for every file under it.
fn find_problems(files: &[PathBuf]) -> BTreeMap<PathBuf, Vec<String>> {
    let mut problems: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    for file in files {
        let mut prefix = PathBuf::new();
        for component in file.components() {
            prefix.push(component);
            // Only names can be non-portable. A root, a Windows drive prefix (whose `:` is
            // legal), `.` and `..` are not names.
            let Component::Normal(name) = component else {
                continue;
            };
            if problems.contains_key(&prefix) {
                continue;
            }
            let reasons = name_problems(&name.to_string_lossy());
            if !reasons.is_empty() {
                problems.insert(prefix.clone(), reasons);
            }
        }
    }
    problems
}

/// Why one path component can't be used as a name on Windows, or nothing.
///
/// The rules match pre-commit-hooks' `check-illegal-windows-names`, which come from
/// Microsoft's "Naming Files, Paths, and Namespaces". macOS and Linux reject only `/` and NUL,
/// which git can't store in a name anyway, so Windows decides what is portable.
fn name_problems(name: &str) -> Vec<String> {
    let mut reasons = vec![];

    // Windows opens the device for a reserved name with any extension, so `aux.txt` is AUX.
    // It also drops spaces before the extension, so `aux .txt` is AUX too.
    let base = name.split('.').next().unwrap_or(name).trim_end_matches(' ');
    if is_reserved_device_name(base) {
        reasons.push(format!("\"{base}\" is a reserved device name on Windows"));
    }

    let mut illegal: Vec<char> = vec![];
    for c in name.chars() {
        if is_illegal_char(c) && !illegal.contains(&c) {
            illegal.push(c);
        }
    }
    for c in illegal {
        let shown = if c.is_ascii_control() {
            format!("control character {}", c.escape_debug())
        } else {
            format!("'{c}'")
        };
        reasons.push(format!("contains {shown}, which Windows does not allow"));
    }

    // Windows strips a trailing space or period when it creates a file, so the name on disk
    // would differ from the name in the repository.
    if let Some(last) = name.chars().last()
        && (last == ' ' || last == '.')
    {
        let what = if last == ' ' { "a space" } else { "a period" };
        reasons.push(format!("ends with {what}, which Windows does not allow"));
    }

    reasons
}

fn is_reserved_device_name(base: &str) -> bool {
    let upper = base.to_ascii_uppercase();
    if matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL") {
        return true;
    }
    // COM0-COM9 and LPT0-LPT9, plus the superscript digits Windows also treats as ports.
    let Some(digit) = upper
        .strip_prefix("COM")
        .or_else(|| upper.strip_prefix("LPT"))
    else {
        return false;
    };
    let mut chars = digit.chars();
    matches!(
        (chars.next(), chars.next()),
        (Some('0'..='9' | '¹' | '²' | '³'), None)
    )
}

fn is_illegal_char(c: char) -> bool {
    matches!(c, '<' | '>' | ':' | '"' | '\\' | '|' | '?' | '*') || ('\0'..='\x1f').contains(&c)
}

/// The path with control characters escaped, so a name holding a newline or an escape
/// sequence can't garble the report.
fn display(path: &str) -> String {
    path.chars()
        .map(|c| {
            if c.is_control() {
                c.escape_debug().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn problems(files: &[&str]) -> Vec<(String, Vec<String>)> {
        let files: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
        find_problems(&files)
            .into_iter()
            // Join with `/` so the expectations hold where the separator is `\`.
            .map(|(p, r)| {
                let p = p
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().into_owned())
                    .collect::<Vec<_>>()
                    .join("/");
                (p, r)
            })
            .collect()
    }

    #[test]
    fn portable_names_pass() {
        assert!(
            problems(&[
                "README.md",
                "src/main.rs",
                ".github/workflows/ci.yml",
                "console.log",
                "auxiliary/file.txt",
                "com10.txt",
                "lpt.txt",
                "./relative/../path.txt",
                "dir.with.dots/file",
            ])
            .is_empty()
        );
    }

    #[test]
    fn reserved_device_names() {
        for name in [
            "CON", "con", "PRN", "Aux", "nul", "COM0", "com9", "LPT1", "lpt0", "COM¹", "LPT³",
        ] {
            assert_eq!(
                name_problems(name),
                vec![format!("\"{name}\" is a reserved device name on Windows")],
                "{name}"
            );
        }
    }

    #[test]
    fn reserved_device_names_with_extensions() {
        assert_eq!(
            name_problems("aux.txt"),
            vec!["\"aux\" is a reserved device name on Windows"]
        );
        assert_eq!(
            name_problems("NUL.tar.gz"),
            vec!["\"NUL\" is a reserved device name on Windows"]
        );
    }

    #[test]
    fn reserved_device_names_with_spaces_before_the_extension() {
        assert_eq!(
            name_problems("aux .txt"),
            vec!["\"aux\" is a reserved device name on Windows"]
        );
        assert_eq!(
            name_problems("COM1  .log"),
            vec!["\"COM1\" is a reserved device name on Windows"]
        );
        assert!(name_problems("auxiliary .txt").is_empty());
    }

    #[test]
    fn reserved_names_in_directories() {
        assert_eq!(
            problems(&["src/aux/a.rs", "src/aux/b.rs", "con/x"]),
            vec![
                (
                    "con".to_string(),
                    vec!["\"con\" is a reserved device name on Windows".to_string()]
                ),
                (
                    "src/aux".to_string(),
                    vec!["\"aux\" is a reserved device name on Windows".to_string()]
                ),
            ]
        );
    }

    #[test]
    fn illegal_characters() {
        for c in ['<', '>', ':', '"', '\\', '|', '?', '*'] {
            assert_eq!(
                name_problems(&format!("a{c}b.txt")),
                vec![format!("contains '{c}', which Windows does not allow")],
            );
        }
        assert_eq!(
            name_problems("a\tb\x01"),
            vec![
                "contains control character \\t, which Windows does not allow",
                "contains control character \\u{1}, which Windows does not allow",
            ]
        );
        assert_eq!(
            name_problems("a::b"),
            vec!["contains ':', which Windows does not allow"]
        );
    }

    #[test]
    fn trailing_space_or_period() {
        assert_eq!(
            name_problems("file "),
            vec!["ends with a space, which Windows does not allow"]
        );
        assert_eq!(
            name_problems("file."),
            vec!["ends with a period, which Windows does not allow"]
        );
        assert_eq!(
            problems(&["dir./file.txt"]),
            vec![(
                "dir.".to_string(),
                vec!["ends with a period, which Windows does not allow".to_string()]
            )]
        );
    }

    #[test]
    fn several_problems_in_one_name() {
        assert_eq!(
            name_problems("CON:."),
            vec![
                "contains ':', which Windows does not allow",
                "ends with a period, which Windows does not allow",
            ]
        );
        assert_eq!(
            name_problems("con.a?."),
            vec![
                "\"con\" is a reserved device name on Windows",
                "contains '?', which Windows does not allow",
                "ends with a period, which Windows does not allow",
            ]
        );
    }

    #[test]
    fn display_escapes_control_characters() {
        assert_eq!(display("a\nb\x1b"), "a\\nb\\u{1b}");
        assert_eq!(display("ünïcode"), "ünïcode");
    }
}
