use crate::baseline::Mode;
use crate::hook_options::HookOptions;

/// Run the check hook
///
/// Runs each step's check command, which by convention only reports problems.
/// If the `check` hook sets `fix = true` in `hk.pkl`, or `--fix` is passed, hk
/// runs fix commands instead and can modify and stage files.
///
/// When the findings baseline (`hk-baseline.json` by default) exists, a step
/// with a `diagnostic_format` fails only on findings that are not in it.
#[derive(usage_rs::Args)]
pub struct Check {
    #[usage(flatten)]
    pub(crate) hook: HookOptions,
    /// Ignore the findings baseline for this run, so every finding counts
    #[usage(long, conflicts("--update-baseline", "--prune-baseline"))]
    pub no_baseline: bool,
    /// Remove baseline entries that this run no longer finds, in the steps and files it checked. New findings still fail
    #[usage(long, conflicts("--update-baseline"))]
    pub prune_baseline: bool,
    /// Record this run's findings in the baseline, creating it if needed. Entries for steps and files the run did not check are kept
    #[usage(long)]
    pub update_baseline: bool,
    /// Run only each step's `check_diff` command and skip steps without one.
    /// Used by `hk lsp` to read the patches a formatter would apply.
    #[usage(long, hide)]
    pub(crate) check_diff_only: bool,
}

impl Check {
    pub(crate) async fn run(self) -> crate::Result<()> {
        let mut hook = self.hook;
        hook.baseline_mode = if self.update_baseline {
            Mode::Update
        } else if self.prune_baseline {
            Mode::Prune
        } else if self.no_baseline {
            Mode::Off
        } else {
            Mode::Check
        };
        if self.check_diff_only {
            crate::step::set_check_diff_only();
            // A hook with `fix = true` would otherwise run fix commands.
            hook.check = true;
            hook.fix = false;
        }
        hook.run("check").await
    }
}
