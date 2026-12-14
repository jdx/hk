//! Parsing output from check commands.
//!
//! This module handles parsing the output of `check_list_files` and `check_diff`
//! commands to extract the list of files that need to be fixed.
//!
//! - `check_list_files`: Outputs one file path per line
//! - `check_diff`: Outputs unified diff format, files extracted from `---` and `+++` lines

use indexmap::IndexSet;
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use xx::file::display_path;

use super::types::Step;
use super::{header_pairs, header_path, strips_git_prefixes};

pub(crate) struct DiffFiles {
    pub files: Vec<PathBuf>,
    pub created: Vec<PathBuf>,
    pub extras: Vec<PathBuf>,
    /// Paths the patch changes that the job holds no lock on. A path in the
    /// step's `dir`, where the patch is applied, that is not a job file
    /// although the same path read from the root is one, or that does not
    /// exist yet. Or a path that names a job file only once resolved, as
    /// through a symlink: file locks go by the path as written.
    pub outside_job: Vec<PathBuf>,
}

/// Attempt to canonicalize a path, falling back to the original if it fails.
///
/// This is useful for comparing paths that may have been deleted or renamed,
/// where canonicalization would fail but we still want to match them.
pub(crate) fn try_canonicalize(path: &PathBuf) -> PathBuf {
    match path.canonicalize() {
        Ok(p) => p,
        Err(err) => {
            warn!("failed to canonicalize file: {} {err}", display_path(path));
            path.to_path_buf()
        }
    }
}

impl Step {
    /// Parse check_list_files output to extract files needing fixes.
    ///
    /// The command outputs one file path per line. This function:
    /// 1. Parses each line as a file path
    /// 2. Canonicalizes paths for comparison
    /// 3. Filters to only include files from the original input
    ///
    /// # Arguments
    ///
    /// * `original_files` - The files that were passed to the check command
    /// * `stdout` - The stdout output from check_list_files
    /// * `dir` - The step's rendered `dir`. Tools that run there usually print
    ///   paths relative to it, but some print paths relative to the root, so a
    ///   relative path matches a job file under either reading.
    ///
    /// # Returns
    ///
    /// A tuple of:
    /// * Files from original_files that were listed in the output
    /// * Extra files that were listed but not in original_files (warnings)
    pub(crate) fn filter_files_from_check_list(
        &self,
        original_files: &[PathBuf],
        stdout: &str,
        dir: Option<&str>,
    ) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let originals: HashSet<PathBuf> = original_files.iter().map(try_canonicalize).collect();
        let mut listed: HashSet<PathBuf> = HashSet::new();
        let mut extras: IndexSet<PathBuf> = IndexSet::new();
        for line in stdout.lines() {
            let path = PathBuf::from(line);
            let in_dir = dir
                .filter(|_| path.is_relative())
                .map(|dir| Path::new(dir).join(&path))
                .filter(|path| path.symlink_metadata().is_ok());
            let mut candidates: Vec<PathBuf> = in_dir.iter().map(try_canonicalize).collect();
            candidates.push(if path.symlink_metadata().is_ok() {
                try_canonicalize(&path)
            } else {
                path.clone()
            });
            let matched: Vec<PathBuf> = candidates
                .iter()
                .filter(|path| originals.contains(*path))
                .cloned()
                .collect();
            if !matched.is_empty() {
                listed.extend(matched);
            } else {
                extras.extend(candidates.into_iter().next());
            }
        }
        let files: Vec<PathBuf> = original_files
            .iter()
            .filter(|f| listed.contains(&try_canonicalize(f)))
            .cloned()
            .collect();
        (files, extras.into_iter().collect())
    }

    /// Parse unified diff output to extract files needing fixes.
    ///
    /// Extracts file paths from `---` and `+++` lines in unified diff format.
    /// Handles both standard diff output and git-style diffs with `a/` and `b/` prefixes.
    ///
    /// Also handles timestamp suffixes (e.g., `--- file.py\t2025-01-01 12:00:00`).
    ///
    /// # Arguments
    ///
    /// * `original_files` - The files that were passed to the check command
    /// * `stdout` - The stdout output containing unified diff
    /// * `dir` - The step's rendered `dir`, where the patch would apply, which
    ///   decides how a patch that only creates or deletes files reads its paths
    ///
    /// # Returns
    ///
    /// A tuple of:
    /// * Files from original_files that appear in the diff
    /// * Extra files in the diff but not in original_files (warnings)
    pub(crate) fn filter_files_from_check_diff(
        &self,
        original_files: &[PathBuf],
        stdout: &str,
        dir: Option<&str>,
    ) -> DiffFiles {
        // Match the paths that patch application will use: side directories
        // looked for and absolute headers made relative in the command's
        // working directory.
        let base = PathBuf::from(dir.unwrap_or("."));
        let stdout = super::normalize_diff_paths_in(stdout, &base);
        let base = base.canonicalize().unwrap_or(base);
        let stdout = super::diff::relativize_diff_paths(&stdout, &base);

        // Parse unified diff format to extract file names from --- and +++ lines
        let mut listed: IndexSet<String> = IndexSet::new();
        let mut created: IndexSet<String> = IndexSet::new();

        // Only header pairs outside hunk bodies are read: a hunk can hold lines
        // that look like headers, such as a removed `-- x`.
        let strip_prefixes = strips_git_prefixes(&stdout, &base);
        for (old, new) in header_pairs(&stdout) {
            let creates_file = header_path(old) == "/dev/null";
            for (side, prefix, is_new) in [(old, "a/", false), (new, "b/", true)] {
                let path = header_path(side);
                // A created or deleted file has `/dev/null` on the other side.
                if path == "/dev/null" {
                    continue;
                }
                let path = if strip_prefixes {
                    path.strip_prefix(prefix).unwrap_or(&path)
                } else {
                    &path
                };
                if creates_file && is_new {
                    created.insert(path.to_string());
                } else {
                    listed.insert(path.to_string());
                }
            }
        }
        // The command ran in the step's `dir`, so a relative path usually names
        // a file there, but some tools print paths relative to the root. Each
        // reading that names a job file matches: an extra file only means the
        // fixer or staging touches one it didn't need to, while picking one
        // reading could lose the fix to the other.
        // A path with no file in `dir` has only its root reading, yet `dir` is
        // where the patch looks for it.
        let mut missing_in_dir: Vec<PathBuf> = Vec::new();
        let readings: Vec<Vec<PathBuf>> = listed
            .into_iter()
            .map(|path| {
                let path = Path::new(&path);
                let in_dir = dir
                    .filter(|_| path.is_relative())
                    .map(|dir| Path::new(dir).join(path));
                let in_dir = in_dir.filter(|in_dir| {
                    let exists = in_dir.symlink_metadata().is_ok();
                    if !exists {
                        missing_in_dir.push(in_dir.clone());
                    }
                    exists
                });
                in_dir.into_iter().chain([path.to_path_buf()]).collect()
            })
            .collect();
        let (files, extras, strays) = match_listed_files(original_files, &readings);
        DiffFiles {
            files,
            created: created.into_iter().map(PathBuf::from).collect(),
            extras,
            outside_job: missing_in_dir.into_iter().chain(strays).collect(),
        }
    }
}

/// The files in `original_files` that the `listed` paths name, and the
/// canonicalized listed paths that name none of them. Each listed path comes
/// as its possible readings, the one in the step's `dir` first when there are
/// two; every reading that names a file matches it, and the path is an extra
/// only if none does.
///
/// Paths are matched as written first, which is how tools usually print the
/// paths they were given. Only a listed path that matches no file that way is
/// canonicalized and compared with every file canonicalized. Canonicalizing
/// every file up front stats each component of each path, which takes tens of
/// milliseconds for a job of a few thousand files.
///
/// The third list holds the paths a patch would change without a lock of the
/// job's on them: the readings in `dir` that exist and name no job file
/// although the same path read from the root names one, and the paths that
/// name a job file only once resolved.
fn match_listed_files(
    original_files: &[PathBuf],
    listed: &[Vec<PathBuf>],
) -> (Vec<PathBuf>, Vec<PathBuf>, Vec<PathBuf>) {
    let originals: HashSet<&Path> = original_files.iter().map(PathBuf::as_path).collect();
    let mut matched: HashSet<&Path> = HashSet::new();
    let mut unmatched: Vec<&[PathBuf]> = Vec::new();
    // Readings in `dir` that didn't match as written, although the root reading
    // did: `dir` may be a symlink, so its reading can name a job file only once
    // canonicalized. A root reading that doesn't match is just not a job file.
    let mut unmatched_in_dir: Vec<&PathBuf> = Vec::new();
    let mut strays: Vec<PathBuf> = Vec::new();
    for readings in listed {
        let direct: Vec<&Path> = readings
            .iter()
            .filter_map(|reading| originals.get(reading.as_path()).copied())
            .collect();
        if direct.is_empty() {
            unmatched.push(readings);
        } else {
            matched.extend(direct);
            if let [in_dir, _] = readings.as_slice()
                && !originals.contains(in_dir.as_path())
            {
                unmatched_in_dir.push(in_dir);
            }
        }
    }
    if !unmatched_in_dir.is_empty() {
        // Resolve just these paths, and look up the result as written, either
        // absolute or relative to where hk runs, rather than canonicalizing
        // every job file.
        let cwd = std::env::current_dir()
            .ok()
            .and_then(|cwd| cwd.canonicalize().ok());
        for in_dir in unmatched_in_dir {
            let mut names_job_file = false;
            // With the whole path resolved, and with only its directory
            // resolved: a job file can itself be a symlink, which the job names
            // by its own path rather than its target's.
            let resolved = [
                in_dir.canonicalize().ok(),
                in_dir
                    .parent()
                    .and_then(|dir| dir.canonicalize().ok())
                    .zip(in_dir.file_name())
                    .map(|(dir, name)| dir.join(name)),
            ];
            for path in resolved.iter().flatten() {
                let relative = cwd.as_deref().and_then(|cwd| path.strip_prefix(cwd).ok());
                for candidate in [Some(path.as_path()), relative].into_iter().flatten() {
                    if let Some(&original) = originals.get(candidate) {
                        matched.insert(original);
                        names_job_file = true;
                    }
                }
            }
            if !names_job_file || !spelled_as_job_file(in_dir, &originals) {
                strays.push(in_dir.clone());
            }
        }
    }
    let mut extras: IndexSet<PathBuf> = IndexSet::new();
    if !unmatched.is_empty() {
        let mut by_canonical: HashMap<PathBuf, Vec<&Path>> = HashMap::new();
        for file in original_files {
            by_canonical
                .entry(try_canonicalize(file))
                .or_default()
                .push(file);
        }
        for readings in unmatched {
            let canonical: Vec<PathBuf> = readings.iter().map(try_canonicalize).collect();
            let hits: Vec<&Path> = canonical
                .iter()
                .filter_map(|path| by_canonical.get(path))
                .flatten()
                .copied()
                .collect();
            if hits.is_empty() {
                extras.extend(canonical.into_iter().next());
            } else {
                if matches!(canonical.as_slice(), [in_dir, _] if !by_canonical.contains_key(in_dir))
                    || !spelled_as_job_file(&readings[0], &originals)
                {
                    strays.push(readings[0].clone());
                }
                matched.extend(hits);
            }
        }
    }
    let files: IndexSet<PathBuf> = original_files
        .iter()
        .filter(|f| matched.contains(f.as_path()))
        .cloned()
        .collect();
    (
        files.into_iter().collect(),
        extras.into_iter().collect(),
        strays,
    )
}

/// Whether `path` is one of the job's files as the job spells it, resolving no
/// symlink: without `.` components, and relative to where hk runs or absolute.
/// A job's file locks cover a path only under that spelling.
fn spelled_as_job_file(path: &Path, originals: &HashSet<&Path>) -> bool {
    let mut plain = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            // What `..` names depends on whether the component before it is a
            // symlink.
            Component::ParentDir => return false,
            component => plain.push(component),
        }
    }
    if originals.contains(plain.as_path()) {
        return true;
    }
    let Ok(cwd) = std::env::current_dir() else {
        return false;
    };
    match plain.strip_prefix(&cwd) {
        Ok(relative) => originals.contains(relative),
        Err(_) => plain.is_relative() && originals.contains(cwd.join(&plain).as_path()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn check_list_matches_job_files_relative_to_dir_or_root() {
        // Tests run from the crate root, so `Cargo.toml` names a file relative
        // to the root. The step's `dir` holds a file of the same name.
        let dir = tempfile::tempdir().unwrap();
        let in_dir = dir.path().join("Cargo.toml");
        std::fs::write(&in_dir, "").unwrap();
        let root = PathBuf::from("Cargo.toml");
        let dir_str = dir.path().to_str();
        let step = Step::default();

        let (files, extras) =
            step.filter_files_from_check_list(std::slice::from_ref(&root), "Cargo.toml\n", dir_str);
        assert_eq!(files, vec![root.clone()]);
        assert!(extras.is_empty());

        let (files, _) = step.filter_files_from_check_list(
            std::slice::from_ref(&in_dir),
            "Cargo.toml\n",
            dir_str,
        );
        assert_eq!(files, vec![in_dir.clone()]);

        let (files, extras) = step.filter_files_from_check_list(
            std::slice::from_ref(&in_dir),
            "missing.py\n",
            dir_str,
        );
        assert!(files.is_empty());
        assert_eq!(extras, vec![PathBuf::from("missing.py")]);
    }

    #[test]
    fn check_diff_matches_job_files_as_written_or_canonicalized() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.txt");
        let b = dir.path().join("b.txt");
        let c = dir.path().join("c.txt");
        for f in [&a, &b, &c] {
            std::fs::write(f, "x").unwrap();
        }
        let dot_b = dir.path().join(".").join("b.txt");
        let missing = dir.path().join("missing.txt");
        let diff = diff_naming(&[&a, &dot_b, &missing]);
        let step = Step::default();

        let DiffFiles {
            files,
            created,
            extras,
            ..
        } = step.filter_files_from_check_diff(&[c.clone(), b.clone(), a.clone()], &diff, None);
        // Job order is kept; `./b.txt` names `b.txt` once canonicalized.
        assert_eq!(files, vec![b, a]);
        assert!(created.is_empty());
        assert_eq!(extras.len(), 1);
        assert!(extras[0].ends_with("missing.txt"), "{extras:?}");
    }

    #[test]
    fn check_diff_reads_a_quoted_path_with_a_tab() {
        let step = Step::default();
        let tabbed = PathBuf::from("foo\tbar.txt");
        let files = vec![PathBuf::from("foo"), tabbed.clone()];
        let stdout = "--- \"a/foo\\tbar.txt\"\n+++ \"b/foo\\tbar.txt\"\n@@ -1 +1 @@\n-x  \n+x\n";
        let DiffFiles {
            files: matched,
            created,
            extras,
            ..
        } = step.filter_files_from_check_diff(&files, stdout, None);
        assert_eq!(matched, vec![tabbed]);
        assert!(created.is_empty());
        assert!(extras.is_empty());
    }

    #[test]
    fn check_diff_reads_a_deletion_only_patch_as_applying_would() {
        // `a/old.txt` names `old.txt` when that exists in the step's dir and
        // `a/old.txt` doesn't, as when the patch is applied.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("old.txt"), "x\n").unwrap();
        let step = Step::default();
        let job_file = dir.path().join("old.txt");
        let diff = "--- a/old.txt\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n";
        let DiffFiles { files, extras, .. } = step.filter_files_from_check_diff(
            std::slice::from_ref(&job_file),
            diff,
            dir.path().to_str(),
        );
        assert_eq!(files, vec![job_file]);
        assert!(extras.is_empty());
    }

    #[test]
    fn side_directories_are_looked_for_in_the_steps_dir() {
        // terraform prints `old/x.tf` and `new/x.tf` for `x.tf` in its dir,
        // unless `old` is a real directory there, as when the patch is
        // applied in that dir.
        let root = tempfile::tempdir().unwrap();
        let pkg = root.path().join("pkg");
        std::fs::create_dir_all(&pkg).unwrap();
        std::fs::write(pkg.join("x.tf"), "x\n").unwrap();
        let file = pkg.join("x.tf");
        let diff = "--- old/x.tf\n+++ new/x.tf\n@@ -1 +1 @@\n-x\n+y\n";
        let step = Step::default();
        let files =
            step.filter_files_from_check_diff(std::slice::from_ref(&file), diff, pkg.to_str());
        assert_eq!(files.files, vec![file.clone()]);
        std::fs::create_dir(pkg.join("old")).unwrap();
        let files =
            step.filter_files_from_check_diff(std::slice::from_ref(&file), diff, pkg.to_str());
        assert!(files.files.is_empty());
    }

    #[test]
    fn check_diff_paths_are_read_in_the_steps_dir() {
        // The command ran in `pkg`, so `a/x` names `pkg/x`. A root `x` is also a
        // job file and might be what a tool printing root paths meant, so both
        // match: running the fixer on both can't lose either fix.
        let root = tempfile::tempdir().unwrap();
        let pkg = root.path().join("pkg");
        std::fs::create_dir(&pkg).unwrap();
        std::fs::write(pkg.join("x"), "x\n").unwrap();
        let in_pkg = pkg.join("x");
        // Job files are relative to the root, where hk runs.
        let at_root = PathBuf::from("x");
        let step = Step::default();
        let diff = "--- a/x\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n";
        let files = step.filter_files_from_check_diff(
            &[at_root.clone(), in_pkg.clone()],
            diff,
            pkg.to_str(),
        );
        assert_eq!(files.files, vec![at_root, in_pkg.clone()]);

        // With no root `x` in the job, only `pkg/x` matches, and no extra is
        // reported for the other reading.
        let DiffFiles { files, extras, .. } =
            step.filter_files_from_check_diff(std::slice::from_ref(&in_pkg), diff, pkg.to_str());
        assert_eq!(files, vec![in_pkg]);
        assert!(extras.is_empty());
    }

    #[test]
    fn check_diff_reports_a_path_that_names_another_file_in_the_steps_dir() {
        // The patch is applied in `pkg`, so it changes `pkg/x` whichever file
        // `a/x` matched.
        let root = tempfile::tempdir().unwrap();
        let pkg = root.path().join("pkg");
        std::fs::create_dir(&pkg).unwrap();
        let in_pkg = pkg.join("x");
        let at_root = PathBuf::from("x");
        let step = Step::default();
        let diff = "--- a/x\n+++ b/x\n@@ -1 +1 @@\n-x\n+y\n";
        let parse =
            |files: &[PathBuf]| step.filter_files_from_check_diff(files, diff, pkg.to_str());

        // No `pkg/x`: the patch finds no file there now, but one can appear.
        let parsed = parse(std::slice::from_ref(&at_root));
        assert_eq!(parsed.files, vec![at_root.clone()]);
        assert!(parsed.extras.is_empty());
        assert_eq!(parsed.outside_job, vec![in_pkg.clone()]);

        // `pkg/x` exists and only the root `x` is a job file.
        std::fs::write(&in_pkg, "x\n").unwrap();
        let parsed = parse(std::slice::from_ref(&at_root));
        assert_eq!(parsed.files, vec![at_root.clone()]);
        assert!(parsed.extras.is_empty());
        assert_eq!(parsed.outside_job, vec![in_pkg.clone()]);

        // `pkg/x` is a job file, alone or with the root `x`.
        assert!(parse(std::slice::from_ref(&in_pkg)).outside_job.is_empty());
        assert!(parse(&[at_root, in_pkg.clone()]).outside_job.is_empty());

        // Without a `dir` the path has one reading.
        let diff = format!("--- {0}\n+++ {0}\n@@ -1 +1 @@\n-x\n+y\n", in_pkg.display());
        let parsed = step.filter_files_from_check_diff(std::slice::from_ref(&in_pkg), &diff, None);
        assert_eq!(parsed.files, vec![in_pkg]);
        assert!(parsed.outside_job.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn check_diff_reports_a_path_that_names_a_job_file_only_once_resolved() {
        // `alias` links to `pkg`: `alias/x` and `pkg/x` are one file with two
        // lock keys.
        let root = tempfile::tempdir().unwrap();
        let pkg = root.path().canonicalize().unwrap().join("pkg");
        std::fs::create_dir(&pkg).unwrap();
        std::fs::write(pkg.join("x"), "x\n").unwrap();
        let alias = root.path().join("alias");
        std::os::unix::fs::symlink(&pkg, &alias).unwrap();
        let job_file = alias.join("x");
        let step = Step::default();
        let diff_for =
            |path: &Path| format!("--- {0}\n+++ {0}\n@@ -1 +1 @@\n-x\n+y\n", path.display());

        let parsed = step.filter_files_from_check_diff(
            std::slice::from_ref(&job_file),
            &diff_for(&pkg.join("x")),
            None,
        );
        assert_eq!(parsed.files, vec![job_file.clone()]);
        assert!(parsed.extras.is_empty());
        assert_eq!(parsed.outside_job, vec![pkg.join("x")]);

        // Another spelling of the job file's own path is the same lock key.
        // Tests run from the crate root, so `Cargo.toml` is a file here.
        let relative = PathBuf::from("Cargo.toml");
        let absolute = std::env::current_dir().unwrap().join(&relative);
        for (job_file, listed) in [
            (&relative, &absolute),
            (&absolute, &relative),
            (&relative, &PathBuf::from("./Cargo.toml")),
        ] {
            let parsed = step.filter_files_from_check_diff(
                std::slice::from_ref(job_file),
                &diff_for(listed),
                None,
            );
            assert_eq!(parsed.files, vec![job_file.clone()]);
            assert!(parsed.outside_job.is_empty(), "{}", listed.display());
        }
    }

    #[cfg(unix)]
    #[test]
    fn check_diff_paths_in_a_symlinked_dir_match_the_real_file() {
        // The step runs in `alias`, a link to `pkg`. `a/x` reads as a root `x`,
        // which is a job file, and as `alias/x`, which is `pkg/x`.
        let root = tempfile::tempdir().unwrap();
        // Job files name resolved paths, as they do relative to the root.
        let pkg = root.path().canonicalize().unwrap().join("pkg");
        std::fs::create_dir(&pkg).unwrap();
        std::fs::write(pkg.join("x"), "x\n").unwrap();
        let alias = root.path().join("alias");
        std::os::unix::fs::symlink(&pkg, &alias).unwrap();
        let in_pkg = pkg.join("x");
        let at_root = PathBuf::from("x");
        let step = Step::default();
        let diff = "--- a/x\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n";
        let files = step.filter_files_from_check_diff(
            &[at_root.clone(), in_pkg.clone()],
            diff,
            alias.to_str(),
        );
        assert_eq!(files.files, vec![at_root, in_pkg]);
    }

    #[cfg(unix)]
    #[test]
    fn check_diff_paths_in_a_symlinked_dir_match_a_symlinked_job_file() {
        // `alias` links to `pkg`, and the job file `pkg/link` is itself a link.
        let root = tempfile::tempdir().unwrap();
        let real = root.path().canonicalize().unwrap();
        let pkg = real.join("pkg");
        std::fs::create_dir(&pkg).unwrap();
        std::fs::write(pkg.join("target"), "x\n").unwrap();
        std::os::unix::fs::symlink(pkg.join("target"), pkg.join("link")).unwrap();
        let alias = real.join("alias");
        std::os::unix::fs::symlink(&pkg, &alias).unwrap();
        let link = pkg.join("link");
        let at_root = PathBuf::from("link");
        let step = Step::default();
        let diff = "--- a/link\n+++ b/link\n@@ -1 +1 @@\n-x\n+y\n";
        let files = step.filter_files_from_check_diff(
            &[at_root.clone(), link.clone()],
            diff,
            alias.to_str(),
        );
        assert_eq!(files.files, vec![at_root, link]);
    }

    fn diff_naming(paths: &[&Path]) -> String {
        paths
            .iter()
            .map(|p| format!("--- {p}\n+++ {p}\n@@ -1 +1 @@\n-x\n+y\n", p = p.display()))
            .collect()
    }

    #[cfg(unix)]
    #[test]
    fn check_diff_matches_a_symlinked_path_once_canonicalized() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link.txt");
        std::fs::write(&target, "x").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let step = Step::default();

        // The diff names the job's file only through a symlink to it.
        let DiffFiles { files, extras, .. } = step.filter_files_from_check_diff(
            std::slice::from_ref(&target),
            &diff_naming(&[&link]),
            None,
        );
        assert_eq!(files, vec![target]);
        assert!(extras.is_empty(), "{extras:?}");
    }

    #[cfg(unix)]
    #[test]
    fn check_diff_selects_only_the_alias_it_names_as_written() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.txt");
        let link = dir.path().join("link.txt");
        std::fs::write(&target, "x").unwrap();
        std::os::unix::fs::symlink(&target, &link).unwrap();
        let step = Step::default();
        let job_files = [link.clone(), target.clone()];

        // With a symlink and its target both in the job (only possible with
        // `allow_symlinks`), a diff naming one of them as written selects
        // only that one.
        let DiffFiles { files, extras, .. } =
            step.filter_files_from_check_diff(&job_files, &diff_naming(&[&target]), None);
        assert_eq!(files, vec![target.clone()]);
        assert!(extras.is_empty(), "{extras:?}");
        let files = step.filter_files_from_check_diff(&job_files, &diff_naming(&[&link]), None);
        assert_eq!(files.files, vec![link]);
    }

    #[test]
    fn check_diff_distinguishes_created_files_from_unexpected_files() {
        let diff = "--- /dev/null\n+++ b/go.sum\n@@ -0,0 +1 @@\n+sum\n--- a/go.mod\n+++ b/go.mod\n@@ -1 +1 @@\n-old\n+new\n--- a/other.txt\n+++ b/other.txt\n@@ -1 +1 @@\n-old\n+new\n";
        let parsed =
            Step::default().filter_files_from_check_diff(&[PathBuf::from("go.mod")], diff, None);
        assert_eq!(parsed.files, vec![PathBuf::from("go.mod")]);
        assert_eq!(parsed.created, vec![PathBuf::from("go.sum")]);
        assert_eq!(parsed.extras, vec![PathBuf::from("other.txt")]);
    }

    #[test]
    fn check_diff_preserves_literal_prefix_in_mixed_patch() {
        let diff = "--- /dev/null\n+++ b/new.txt\n@@ -0,0 +1 @@\n+new\n--- sub/existing.txt\n+++ sub/existing.txt\n@@ -1 +1 @@\n-old\n+updated\n";
        let parsed = Step::default().filter_files_from_check_diff(
            &[PathBuf::from("sub/existing.txt")],
            diff,
            None,
        );
        assert_eq!(parsed.files, vec![PathBuf::from("sub/existing.txt")]);
        assert_eq!(parsed.created, vec![PathBuf::from("b/new.txt")]);
        assert!(parsed.extras.is_empty());
    }
}
