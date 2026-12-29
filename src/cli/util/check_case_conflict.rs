use crate::Result;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::PathBuf;
use std::process::Command;

#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
pub struct CheckCaseConflict {
    /// Files to check for case conflicts
    #[usage(arg, required)]
    pub files: Vec<PathBuf>,
}

impl CheckCaseConflict {
    pub async fn run(&self) -> Result<()> {
        // Get all files from the repo
        let repo_files = get_repo_files()?;

        // Combine repo files with files being checked, deduplicating to avoid
        // false positives when the same file appears in both lists (e.g., a staged
        // file that's already tracked by git)
        let all_files: Vec<PathBuf> = repo_files
            .into_iter()
            .chain(self.files.iter().map(|file| {
                // hk passes `-x` as `./-x`; git lists it without the `./`.
                file.strip_prefix(".").unwrap_or(file).to_path_buf()
            }))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect();

        let conflicts = find_case_conflicts(&all_files);

        if !conflicts.is_empty() {
            for conflict_group in conflicts {
                println!("Case conflict:");
                for file in conflict_group {
                    println!("  {}", file.display());
                }
            }
            return Err(jdx_err::err!("Case conflicts found in file paths"));
        }

        Ok(())
    }
}

fn get_repo_files() -> Result<Vec<PathBuf>> {
    // `-z` gives raw, NUL-separated paths. Without it, git quotes and escapes any
    // path with non-ASCII or special characters (`"caf\303\251.txt"`), which then
    // never matches the path being checked.
    let output = Command::new("git").args(["ls-files", "-z"]).output();

    match output {
        Ok(output) if output.status.success() => Ok(parse_ls_files_z(&output.stdout)),
        _ => {
            // If not in a git repo or git command fails, just return empty
            Ok(vec![])
        }
    }
}

fn parse_ls_files_z(stdout: &[u8]) -> Vec<PathBuf> {
    stdout
        .split(|&b| b == 0)
        .filter(|path| !path.is_empty())
        .map(path_from_bytes)
        .collect()
}

#[cfg(unix)]
fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    use std::os::unix::ffi::OsStrExt;
    PathBuf::from(std::ffi::OsStr::from_bytes(bytes))
}

#[cfg(not(unix))]
fn path_from_bytes(bytes: &[u8]) -> PathBuf {
    PathBuf::from(String::from_utf8_lossy(bytes).into_owned())
}

fn find_case_conflicts(files: &[PathBuf]) -> Vec<Vec<PathBuf>> {
    // Every file plus every ancestor directory, so `Foo/a` and `foo/b` conflict
    // on their directory even though the file paths differ.
    let mut paths: BTreeSet<PathBuf> = BTreeSet::new();
    let mut dirs: HashSet<PathBuf> = HashSet::new();
    for file in files {
        paths.insert(file.clone());
        for ancestor in file.ancestors().skip(1) {
            if ancestor.as_os_str().is_empty() {
                continue;
            }
            paths.insert(ancestor.to_path_buf());
            dirs.insert(ancestor.to_path_buf());
        }
    }

    let mut case_map: BTreeMap<Vec<u8>, Vec<PathBuf>> = BTreeMap::new();
    for path in paths {
        let key = case_insensitive_key(&path);
        case_map.entry(key).or_default().push(path);
    }

    case_map
        .into_values()
        .filter(|group| group.len() > 1)
        // A file group whose members differ only through a conflicting parent
        // directory is already reported by that directory's group.
        .filter(|group| {
            group.iter().any(|p| dirs.contains(p))
                || group
                    .iter()
                    .map(|p| p.parent())
                    .collect::<HashSet<_>>()
                    .len()
                    == 1
        })
        .collect()
}

/// Lowercases the UTF-8 parts of a path and keeps any other bytes as they are, so
/// names that differ only in bytes that aren't UTF-8 never compare as equal.
fn case_insensitive_key(path: &std::path::Path) -> Vec<u8> {
    let mut key = Vec::new();
    for chunk in path.as_os_str().as_encoded_bytes().utf8_chunks() {
        key.extend_from_slice(chunk.valid().to_lowercase().as_bytes());
        key.extend_from_slice(chunk.invalid());
    }
    key
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_no_conflicts() {
        let files = vec![
            PathBuf::from("file1.txt"),
            PathBuf::from("file2.txt"),
            PathBuf::from("dir/file3.txt"),
        ];
        let conflicts = find_case_conflicts(&files);
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_simple_conflict() {
        let files = vec![PathBuf::from("README.md"), PathBuf::from("readme.md")];
        let conflicts = find_case_conflicts(&files);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].len(), 2);
    }

    #[test]
    fn test_multiple_conflicts() {
        let files = vec![
            PathBuf::from("File1.txt"),
            PathBuf::from("file1.txt"),
            PathBuf::from("FILE1.TXT"),
            PathBuf::from("Other.md"),
            PathBuf::from("other.md"),
        ];
        let conflicts = find_case_conflicts(&files);
        assert_eq!(conflicts.len(), 2);

        // Check that we have one group of 3 and one group of 2
        let sizes: Vec<usize> = conflicts.iter().map(|g| g.len()).collect();
        assert!(sizes.contains(&3));
        assert!(sizes.contains(&2));
    }

    #[test]
    fn test_path_with_directory() {
        let files = vec![
            PathBuf::from("src/Main.rs"),
            PathBuf::from("src/main.rs"),
            PathBuf::from("src/lib.rs"),
        ];
        let conflicts = find_case_conflicts(&files);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].len(), 2);
    }

    #[test]
    fn test_no_conflict_different_dirs() {
        let files = vec![
            PathBuf::from("dir1/file.txt"),
            PathBuf::from("dir2/file.txt"),
        ];
        let conflicts = find_case_conflicts(&files);
        // These don't conflict because full paths are different
        assert!(conflicts.is_empty());
    }

    #[test]
    fn test_conflict_different_extensions() {
        let files = vec![PathBuf::from("File.txt"), PathBuf::from("file.TXT")];
        let conflicts = find_case_conflicts(&files);
        assert_eq!(conflicts.len(), 1);
        assert_eq!(conflicts[0].len(), 2);
    }

    #[test]
    fn test_directory_level_conflict() {
        let files = vec![PathBuf::from("Foo/a.txt"), PathBuf::from("foo/b.txt")];
        let conflicts = find_case_conflicts(&files);
        assert_eq!(
            conflicts,
            vec![vec![PathBuf::from("Foo"), PathBuf::from("foo")]]
        );
    }

    #[test]
    fn test_nested_directory_conflict_and_same_file_name() {
        let files = vec![PathBuf::from("a/Foo/x.txt"), PathBuf::from("a/foo/x.txt")];
        let conflicts = find_case_conflicts(&files);
        assert_eq!(
            conflicts,
            vec![vec![PathBuf::from("a/Foo"), PathBuf::from("a/foo")]]
        );
    }

    #[test]
    fn test_parse_ls_files_z_keeps_paths_unquoted() {
        let stdout = "Caf\u{e9}.txt\0dir/with space.md\0tab\there\0".as_bytes();
        assert_eq!(
            parse_ls_files_z(stdout),
            vec![
                PathBuf::from("Caf\u{e9}.txt"),
                PathBuf::from("dir/with space.md"),
                PathBuf::from("tab\there"),
            ]
        );
    }

    #[test]
    fn test_non_ascii_conflict() {
        let files = vec![
            PathBuf::from("Caf\u{c9}.txt"),
            PathBuf::from("caf\u{e9}.txt"),
        ];
        let conflicts = find_case_conflicts(&files);
        assert_eq!(conflicts.len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn test_distinct_non_utf8_names_do_not_conflict() {
        let files = parse_ls_files_z(b"file-\xfe.txt\0file-\xff.txt\0");
        assert_eq!(files.len(), 2);
        assert!(find_case_conflicts(&files).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn test_non_utf8_names_differing_in_case_conflict() {
        let files = parse_ls_files_z(b"File-\xfe.txt\0file-\xfe.txt\0");
        assert_eq!(find_case_conflicts(&files).len(), 1);
    }
}
