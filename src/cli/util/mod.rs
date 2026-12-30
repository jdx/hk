mod betterleaks_commits;
mod betterleaks_staged;
mod byte_order_marker;
mod check_added_large_files;
mod check_case_conflict;
mod check_conventional_commit;
mod check_executables_have_shebangs;
mod check_merge_conflict;
mod check_portable_filenames;
mod check_shebang_scripts_are_executable;
mod check_symlinks;
mod check_vcs_permalinks;
mod commit_scan;
mod destroyed_symlinks;
mod detect_private_key;
mod end_of_file_fixer;
mod fix_smart_quotes;
mod forbid_submodules;
mod format_diff;
mod git_exec_bit;
mod gitleaks_commits;
mod kingfisher_commits;
mod mixed_line_ending;
mod no_commit_to_branch;
mod no_fixup_commits;
mod python_check_ast;
mod python_debug_statements;
mod sarif_diff;
mod shebang;
mod text_files;
mod trailing_whitespace;

pub use betterleaks_commits::BetterleaksCommits;
pub use betterleaks_staged::BetterleaksStaged;
pub use byte_order_marker::{CheckByteOrderMarker, FixByteOrderMarker};
pub use check_added_large_files::CheckAddedLargeFiles;
pub use check_case_conflict::CheckCaseConflict;
pub use check_conventional_commit::CheckConventionalCommit;
pub use check_executables_have_shebangs::CheckExecutablesHaveShebangs;
pub use check_merge_conflict::CheckMergeConflict;
pub use check_portable_filenames::CheckPortableFilenames;
pub use check_shebang_scripts_are_executable::CheckShebangScriptsAreExecutable;
pub use check_symlinks::CheckSymlinks;
pub use check_vcs_permalinks::CheckVcsPermalinks;
pub use destroyed_symlinks::DestroyedSymlinks;
pub use detect_private_key::DetectPrivateKey;
pub use end_of_file_fixer::EndOfFileFixer;
pub use fix_smart_quotes::FixSmartQuotes;
pub use forbid_submodules::ForbidSubmodules;
pub use format_diff::FormatDiff;
pub use gitleaks_commits::GitleaksCommits;
pub use kingfisher_commits::KingfisherCommits;
pub use mixed_line_ending::MixedLineEnding;
pub use no_commit_to_branch::NoCommitToBranch;
pub use no_fixup_commits::NoFixupCommits;
pub use python_check_ast::PythonCheckAst;
pub use python_debug_statements::PythonDebugStatements;
pub use sarif_diff::SarifDiff;
pub use trailing_whitespace::TrailingWhitespace;

use crate::Result;

/// Utility commands for file operations
#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
pub struct Util {
    #[usage(subcommand)]
    command: UtilCommands,
}

#[derive(Debug, usage_rs::Subcommands)]
enum UtilCommands {
    /// Run betterleaks 2 on the commits in a ref range, for its `scan = "commits"` mode
    BetterleaksCommits(BetterleaksCommits),
    /// Run betterleaks 2 on the staged changes, for its `scan = "staged"` mode
    BetterleaksStaged(BetterleaksStaged),
    /// Check for large files being added to the repository
    CheckAddedLargeFiles(CheckAddedLargeFiles),
    /// Check for UTF-8 byte order marker (BOM)
    CheckByteOrderMarker(CheckByteOrderMarker),
    /// Check for case-insensitive filename conflicts
    CheckCaseConflict(CheckCaseConflict),
    /// Check that a commit message follows the Conventional Commits format
    ///
    /// Titles starting with `fixup! `, `squash! `, or `amend! ` (temporary commits
    /// created for `git rebase --autosquash`) skip validation, as do titles git
    /// generates itself: `Merge branch '`, `Merge branches '`, `Merge tag '`,
    /// `Merge tags '`, `Merge commit '`, `Merge remote-tracking branch '`,
    /// `Merge remote-tracking branches '`, `Merge pull request `, and `Revert "`.
    CheckConventionalCommit(CheckConventionalCommit),
    /// Check that executable files have shebangs
    CheckExecutablesHaveShebangs(CheckExecutablesHaveShebangs),
    /// Check for merge conflict markers
    CheckMergeConflict(CheckMergeConflict),
    /// Check for filenames that can't be checked out on Windows, macOS and Linux alike
    CheckPortableFilenames(CheckPortableFilenames),
    /// Check that files with shebangs are executable
    CheckShebangScriptsAreExecutable(CheckShebangScriptsAreExecutable),
    /// Check for broken symlinks
    CheckSymlinks(CheckSymlinks),
    /// Check for GitHub links to a line on a branch instead of a permalink
    CheckVcsPermalinks(CheckVcsPermalinks),
    /// Check for symlinks replaced by regular files containing their target path
    DestroyedSymlinks(DestroyedSymlinks),
    /// Detect private keys in files
    DetectPrivateKey(DetectPrivateKey),
    /// Check for and optionally fix missing final newlines
    EndOfFileFixer(EndOfFileFixer),
    /// Remove UTF-8 byte order marker (BOM)
    FixByteOrderMarker(FixByteOrderMarker),
    /// Replace smart quotes with plain ASCII quotes
    FixSmartQuotes(FixSmartQuotes),
    /// Check that the repository contains no git submodules
    ForbidSubmodules(ForbidSubmodules),
    /// Print a patch of what a formatter would change, for a `check_diff` command
    FormatDiff(FormatDiff),
    /// Run gitleaks on the commits in a ref range, for its `scan = "commits"` mode
    GitleaksCommits(GitleaksCommits),
    /// Run kingfisher on the commits in a ref range, for its `scan = "commits"` mode
    KingfisherCommits(KingfisherCommits),
    /// Detect and fix mixed line endings
    MixedLineEnding(MixedLineEnding),
    /// Prevent commits to specific branches
    NoCommitToBranch(NoCommitToBranch),
    /// Check that no commit in a ref range is a leftover fixup commit
    NoFixupCommits(NoFixupCommits),
    /// Check Python files for valid syntax
    PythonCheckAst(PythonCheckAst),
    /// Detect Python debug statements
    PythonDebugStatements(PythonDebugStatements),
    /// Print a patch from the fixes in a tool's SARIF report, for a `check_diff` command
    SarifDiff(SarifDiff),
    /// Check for and optionally fix trailing whitespace
    TrailingWhitespace(TrailingWhitespace),
}

impl Util {
    pub async fn run(&self) -> Result<()> {
        match &self.command {
            UtilCommands::BetterleaksCommits(cmd) => cmd.run().await,
            UtilCommands::BetterleaksStaged(cmd) => cmd.run().await,
            UtilCommands::CheckAddedLargeFiles(cmd) => cmd.run().await,
            UtilCommands::CheckByteOrderMarker(cmd) => cmd.run().await,
            UtilCommands::CheckCaseConflict(cmd) => cmd.run().await,
            UtilCommands::CheckConventionalCommit(cmd) => cmd.run().await,
            UtilCommands::CheckExecutablesHaveShebangs(cmd) => cmd.run().await,
            UtilCommands::CheckMergeConflict(cmd) => cmd.run().await,
            UtilCommands::CheckPortableFilenames(cmd) => cmd.run().await,
            UtilCommands::CheckShebangScriptsAreExecutable(cmd) => cmd.run().await,
            UtilCommands::CheckSymlinks(cmd) => cmd.run().await,
            UtilCommands::CheckVcsPermalinks(cmd) => cmd.run().await,
            UtilCommands::DestroyedSymlinks(cmd) => cmd.run().await,
            UtilCommands::DetectPrivateKey(cmd) => cmd.run().await,
            UtilCommands::EndOfFileFixer(cmd) => cmd.run().await,
            UtilCommands::FixByteOrderMarker(cmd) => cmd.run().await,
            UtilCommands::FixSmartQuotes(cmd) => cmd.run().await,
            UtilCommands::ForbidSubmodules(cmd) => cmd.run().await,
            UtilCommands::FormatDiff(cmd) => cmd.run().await,
            UtilCommands::GitleaksCommits(cmd) => cmd.run().await,
            UtilCommands::KingfisherCommits(cmd) => cmd.run().await,
            UtilCommands::MixedLineEnding(cmd) => cmd.run().await,
            UtilCommands::NoCommitToBranch(cmd) => cmd.run().await,
            UtilCommands::NoFixupCommits(cmd) => cmd.run().await,
            UtilCommands::PythonCheckAst(cmd) => cmd.run().await,
            UtilCommands::PythonDebugStatements(cmd) => cmd.run().await,
            UtilCommands::SarifDiff(cmd) => cmd.run().await,
            UtilCommands::TrailingWhitespace(cmd) => cmd.run().await,
        }
    }
}
