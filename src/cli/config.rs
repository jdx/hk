use crate::settings::generated::SETTINGS_META;
use crate::{Result, settings::Settings};
use serde_json::json;

fn unknown_config_key_error(key: &str) -> jdx_err::Report {
    let all_keys: Vec<&str> = SETTINGS_META
        .keys()
        .copied()
        .chain(["jobs", "enabled_profiles", "disabled_profiles"])
        .collect();
    let msg = if let Some(suggestion) = xx::suggest::did_you_mean(key, &all_keys) {
        format!("Unknown configuration key: '{}'. {}", key, suggestion)
    } else {
        format!("Unknown configuration key: '{}'", key)
    };
    jdx_err::err!("{}", msg)
}

/// Inspect hk's configuration
///
/// View hk's effective configuration and where each value comes from.
/// Configuration is merged from multiple sources in precedence order:
/// CLI flags > Environment variables > Git config (local) > Git config (global) >
/// Project config (hk.pkl) > User config (~/.config/hk/config.pkl) > Built-in defaults.
#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
pub struct Config {
    #[usage(subcommand)]
    command: Option<ConfigCommand>,
}

#[derive(Debug, usage_rs::Subcommands)]
enum ConfigCommand {
    /// Print the effective runtime settings
    ///
    /// Shows the merged configuration from all sources, including CLI flags,
    /// environment variables, git config, project config, and user config.
    Dump(ConfigDump),
    /// Explain where a configuration value comes from
    ///
    /// Shows the resolved value, the source it came from (cli, env, git, pkl,
    /// or defaults), and every layer that could affect it, in precedence order.
    Explain(ConfigExplain),
    /// Get a specific configuration value
    ///
    /// Accepts any setting name shown by `hk config dump` (for example
    /// fail_fast, exclude, or skip_steps) plus jobs, enabled_profiles, and
    /// disabled_profiles.
    Get(ConfigGet),
    /// Show the configuration source precedence order
    ///
    /// Lists every configuration source from highest to lowest precedence.
    Sources(ConfigSources),
}

#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
struct ConfigDump {
    /// Output format
    #[usage(long, choices("json", "toml"), default = "json")]
    format: String,
}

#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
struct ConfigGet {
    /// Configuration key to retrieve
    key: String,
}

#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
struct ConfigExplain {
    /// Configuration key to explain
    key: String,
}

#[derive(Debug, usage_rs::Args)]
#[usage(effect = "read")]
struct ConfigSources;

impl Config {
    pub async fn run(&self) -> Result<()> {
        match &self.command {
            Some(ConfigCommand::Dump(cmd)) => cmd.run(),
            Some(ConfigCommand::Get(cmd)) => cmd.run(),
            Some(ConfigCommand::Explain(cmd)) => cmd.run(),
            Some(ConfigCommand::Sources(cmd)) => cmd.run(),
            None => {
                warn!("this output is almost certain to change in a future version");
                let dump = ConfigDump {
                    format: "toml".to_string(),
                };
                dump.run()
            }
        }
    }
}

fn drop_nulls(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => serde_json::Value::Object(
            map.into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, drop_nulls(v)))
                .collect(),
        ),
        serde_json::Value::Array(items) => serde_json::Value::Array(
            items
                .into_iter()
                .filter(|v| !v.is_null())
                .map(drop_nulls)
                .collect(),
        ),
        other => other,
    }
}

impl ConfigDump {
    fn run(&self) -> Result<()> {
        let settings = Settings::try_get()?;
        // Start from full settings based on meta to reduce boilerplate
        let mut map = serde_json::Map::new();
        // Serialize full settings once for generic lookups
        let full = serde_json::to_value(settings.as_ref())?;
        for (key, _meta) in SETTINGS_META.iter() {
            let k = (*key).to_string();
            // Special-case computed values that differ from raw fields
            if k == "jobs" {
                map.insert(k, json!(settings.jobs()));
                continue;
            }
            if let Some(v) = full.get(key) {
                map.insert(k, v.clone());
            }
        }
        // Include derived convenience fields expected by CLI/tests
        map.insert(
            "enabled_profiles".to_string(),
            json!(settings.enabled_profiles()),
        );
        map.insert(
            "disabled_profiles".to_string(),
            json!(settings.disabled_profiles()),
        );
        let output = serde_json::Value::Object(map);

        match self.format.as_str() {
            "json" => println!("{}", serde_json::to_string_pretty(&output)?),
            "toml" => {
                // TOML has no null, so leave unset settings out instead of failing.
                let output = drop_nulls(output);
                let toml_value: toml::Value = serde_json::from_value(output)?;
                println!("{}", toml::to_string_pretty(&toml_value)?);
            }
            _ => unreachable!("Invalid format"),
        }
        Ok(())
    }
}

impl ConfigGet {
    fn run(&self) -> Result<()> {
        let settings = Settings::try_get()?;
        // Derived and computed keys
        let value = if self.key == "jobs" {
            json!(settings.jobs())
        } else if self.key == "enabled_profiles" {
            json!(settings.enabled_profiles())
        } else if self.key == "disabled_profiles" {
            json!(settings.disabled_profiles())
        } else if SETTINGS_META.contains_key(self.key.as_str()) {
            // Generic lookup via serialization
            let full = serde_json::to_value(settings.as_ref())?;
            full.get(&self.key).cloned().ok_or_else(|| {
                jdx_err::err!("Key present in meta but missing in settings: {}", self.key)
            })?
        } else {
            return Err(unknown_config_key_error(&self.key));
        };

        println!("{}", serde_json::to_string(&value)?);
        Ok(())
    }
}

impl ConfigExplain {
    fn run(&self) -> Result<()> {
        // Get the current value
        let settings = Settings::try_get()?;
        // Current value (computed for special keys, generic via meta for the rest)
        let current_value = if self.key == "jobs" {
            json!(settings.jobs())
        } else if self.key == "enabled_profiles" {
            json!(settings.enabled_profiles())
        } else if self.key == "disabled_profiles" {
            json!(settings.disabled_profiles())
        } else if SETTINGS_META.contains_key(self.key.as_str()) {
            let full = serde_json::to_value(settings.as_ref())?;
            full.get(&self.key).cloned().ok_or_else(|| {
                jdx_err::err!("Key present in meta but missing in settings: {}", self.key)
            })?
        } else {
            return Err(unknown_config_key_error(&self.key));
        };

        // Build a resolution report
        let resolution_info = Settings::explain_value(&self.key)?;

        println!("Configuration key: {}", self.key);
        println!("Current value: {}", serde_json::to_string(&current_value)?);
        println!();
        println!("{}", resolution_info);

        Ok(())
    }
}

impl ConfigSources {
    fn run(&self) -> Result<()> {
        // For now, we'll just show that the values come from the merged settings
        // In a more complete implementation, we'd track where each value originated
        println!("Configuration sources (in order of precedence):");
        println!("1. CLI flags");
        println!("2. Environment variables (HK_*)");
        println!("3. Git config (local repo)");
        println!("4. Git config (global/system)");
        println!("5. Project config (hk.pkl)");
        println!("6. User config (~/.config/hk/config.pkl)");
        println!("7. Built-in defaults");
        println!();
        println!("Note: Use 'hk config dump' to see current effective values");
        Ok(())
    }
}
