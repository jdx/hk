//! hk's experimental features, each with a date to revisit it by.
//!
//! On that date someone decides whether the feature becomes stable, is
//! removed, or stays experimental for a while longer. Once the date has
//! passed, `no_experimental_feature_is_past_its_revisit_date` fails, so the
//! decision cannot be forgotten. A command whose help calls it experimental
//! must be listed here, or `every_experimental_command_is_listed` fails.

/// A feature hk ships as experimental.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Only the tests read every field.
#[cfg_attr(not(test), allow(dead_code))]
pub struct Experimental {
    /// What the feature is, as a user would name it.
    pub what: &'static str,
    /// The command it is, for a feature that is a command (`"lsp"` for `hk lsp`).
    pub command: Option<&'static str>,
    /// The date to revisit it by, as `YYYY-MM-DD`.
    pub revisit: &'static str,
}

/// `hk lsp`, the language server for editors.
pub const LSP: Experimental = Experimental {
    what: "hk lsp",
    command: Some("lsp"),
    revisit: "2027-06-14",
};

/// `--sandbox`, OS enforcement of commands declared `read`.
#[cfg_attr(not(test), allow(dead_code))]
pub const SANDBOX: Experimental = Experimental {
    what: "--sandbox",
    command: None,
    revisit: "2027-06-14",
};

/// Every experimental feature.
#[cfg_attr(not(test), allow(dead_code))]
pub const ALL: &[Experimental] = &[LSP, SANDBOX];

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn revisit_date(feature: &Experimental) -> NaiveDate {
        NaiveDate::parse_from_str(feature.revisit, "%Y-%m-%d").unwrap_or_else(|err| {
            panic!(
                "{}: {:?} is not a YYYY-MM-DD date: {err}",
                feature.what, feature.revisit
            )
        })
    }

    #[test]
    fn every_revisit_date_is_a_date() {
        for feature in ALL {
            revisit_date(feature);
        }
    }

    #[test]
    fn no_experimental_feature_is_past_its_revisit_date() {
        let today = chrono::Local::now().date_naive();
        let due: Vec<_> = ALL
            .iter()
            .filter(|feature| revisit_date(feature) <= today)
            .map(|feature| format!("{} (revisit {})", feature.what, feature.revisit))
            .collect();
        assert!(
            due.is_empty(),
            "these experimental features have reached their revisit date: {due:?}. \
             Make each one stable or remove it, or ask jdx for a later date in src/experimental.rs"
        );
    }

    #[test]
    fn every_experimental_command_is_listed() {
        let spec = include_str!("../hk.usage.kdl");
        let commands: Vec<&str> = spec
            .lines()
            .filter_map(|line| {
                let rest = line.trim_start().strip_prefix("cmd ")?;
                let (name, rest) = rest.split_once(' ')?;
                let help = rest.strip_prefix("help=\"")?.split('"').next()?;
                help.to_lowercase().contains("experimental").then_some(name)
            })
            .collect();
        for feature in ALL {
            if let Some(command) = feature.command {
                assert!(
                    commands.contains(&command),
                    "`hk {command}` has a revisit date but its help does not call it experimental"
                );
            }
        }
        for command in commands {
            assert!(
                ALL.iter().any(|feature| feature.command == Some(command)),
                "`hk {command}` is experimental but has no revisit date in src/experimental.rs"
            );
        }
    }
}
