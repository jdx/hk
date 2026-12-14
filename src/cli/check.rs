use crate::hook_options::HookOptions;

/// Run the check hook
///
/// Runs each step's check command, which by convention only reports problems.
/// If the `check` hook sets `fix = true` in `hk.pkl`, or `--fix` is passed, hk
/// runs fix commands instead and can modify and stage files.
#[derive(usage_rs::Args)]
pub struct Check {
    #[usage(flatten)]
    pub(crate) hook: HookOptions,
    /// Run only each step's `check_diff` command and skip steps without one.
    /// Used by `hk lsp` to read the patches a formatter would apply.
    #[usage(long, hide)]
    pub(crate) check_diff_only: bool,
}

impl Check {
    pub async fn run(self) -> crate::Result<()> {
        let mut hook = self.hook;
        if self.check_diff_only {
            crate::step::set_check_diff_only();
            // A hook with `fix = true` would otherwise run fix commands.
            hook.check = true;
            hook.fix = false;
        }
        hook.run("check").await
    }
}
