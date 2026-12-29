use crate::managers::MANAGERS;
use serde::Deserialize;
use std::{collections::BTreeMap, env, fs, io, path::PathBuf};

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    #[serde(default)]
    managers: BTreeMap<String, Settings>,
    check_timeout_secs: Option<std::num::NonZeroU32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    enabled: bool,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let root = env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::home_dir().map(|home| home.join(".config")));
        let Some(root) = root else {
            return Ok(Self::default());
        };
        let path = root.join("updater/config.toml");
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        let config: Self = toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        for name in config.managers.keys() {
            if !MANAGERS.iter().any(|m| m.name() == name) {
                return Err(format!("{}: unknown manager {name}", path.display()));
            }
        }
        Ok(config)
    }

    pub fn timeout(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.check_timeout_secs.map_or(60, |v| v.get() as u64))
    }

    pub fn enabled(&self, name: &str) -> bool {
        self.managers
            .get(name)
            .is_none_or(|settings| settings.enabled)
    }
}
