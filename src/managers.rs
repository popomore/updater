use serde::Deserialize;
use std::{collections::BTreeMap, io, path::Path, process::Command};

pub struct Update {
    pub name: String,
    pub current: String,
    pub candidate: String,
}

type Rows = serde_json::Result<Vec<Update>>;

pub struct Manager {
    pub name: &'static str,
    pub detect: fn() -> bool,
    args: &'static [&'static str],
    upgrade_args: &'static [&'static str],
    parse: fn(&[u8]) -> Rows,
    outdated_exit: Option<i32>,
}

pub const MANAGERS: &[Manager] = &[
    Manager {
        name: "pnpm",
        detect: || Path::new("pnpm-lock.yaml").is_file(),
        args: &["outdated", "--format", "json"],
        upgrade_args: &["update", "--ignore-scripts"],
        parse: pnpm,
        outdated_exit: Some(1),
    },
    Manager {
        name: "mise",
        detect: || true,
        args: &["outdated", "--json"],
        upgrade_args: &["upgrade", "--no-prune"],
        parse: mise,
        outdated_exit: None,
    },
    Manager {
        name: "brew",
        detect: || true,
        args: &["outdated", "--json=v2", "--formula"],
        upgrade_args: &["upgrade", "--formula"],
        parse: brew,
        outdated_exit: None,
    },
];

impl Manager {
    pub fn upgrade(&self, name: &str, apply: bool) -> io::Result<()> {
        if name.is_empty()
            || name.starts_with(['-', '.', '/'])
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"@/.:_+-".contains(&b))
        {
            return Err(io::Error::other("expected one literal package name"));
        }
        let rows = self.query(true)?;
        let mut matches = rows.iter().filter(|r| r.name == name);
        let row = matches
            .next()
            .ok_or_else(|| io::Error::other("no compatible update for this target"))?;
        if matches.next().is_some() || row.current == "missing" {
            return Err(io::Error::other("ambiguous or missing installation"));
        }
        println!("{name}: {} -> {} (candidate)", row.current, row.candidate);
        println!("{} {} {name}", self.name, self.upgrade_args.join(" "));
        if !apply {
            return Ok(());
        }
        let status = Command::new(self.name)
            .args(self.upgrade_args)
            .arg(name)
            .env("HOMEBREW_NO_AUTO_UPDATE", "1")
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!("upgrade failed: {status}")));
        }
        if self.query(true)?.iter().any(|r| r.name == name) {
            return Err(io::Error::other(
                "target still reported outdated after upgrade",
            ));
        }
        println!("{name}: no pending compatible update");
        Ok(())
    }

    pub fn check(&self) -> io::Result<Vec<Update>> {
        self.query(false)
    }

    fn query(&self, compatible: bool) -> io::Result<Vec<Update>> {
        let mut cmd = Command::new(self.name);
        cmd.args(self.args);
        if compatible && self.name == "pnpm" {
            cmd.arg("--compatible");
        }
        let output = cmd.env("HOMEBREW_NO_AUTO_UPDATE", "1").output()?;
        let parsed = (self.parse)(&output.stdout);
        let found = self.outdated_exit.is_some()
            && output.status.code() == self.outdated_exit
            && parsed.as_ref().is_ok_and(|rows| !rows.is_empty());
        if !output.status.success() && !found {
            return Err(io::Error::other(format!(
                "{}: {}",
                output.status,
                String::from_utf8_lossy(&output.stderr).trim()
            )));
        }
        parsed.map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
}

fn pnpm(data: &[u8]) -> Rows {
    #[derive(Deserialize)]
    struct Package {
        current: Option<String>,
        latest: String,
    }
    let packages: BTreeMap<String, Package> = serde_json::from_slice(data)?;
    Ok(packages
        .into_iter()
        .map(|(name, p)| Update {
            name,
            current: p.current.unwrap_or_else(|| "missing".into()),
            candidate: p.latest,
        })
        .collect())
}

fn mise(data: &[u8]) -> Rows {
    #[derive(Deserialize)]
    struct Tool {
        current: String,
        latest: String,
    }
    let tools: BTreeMap<String, Tool> = serde_json::from_slice(data)?;
    Ok(tools
        .into_iter()
        .map(|(name, t)| Update {
            name,
            current: t.current,
            candidate: t.latest,
        })
        .collect())
}

fn brew(data: &[u8]) -> Rows {
    #[derive(Deserialize)]
    struct Report {
        formulae: Vec<Formula>,
    }
    #[derive(Deserialize)]
    struct Formula {
        name: String,
        installed_versions: Vec<String>,
        current_version: String,
    }
    let report: Report = serde_json::from_slice(data)?;
    Ok(report
        .formulae
        .into_iter()
        .map(|f| Update {
            name: f.name,
            current: f.installed_versions.join(", "),
            candidate: f.current_version,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pnpm_missing_install() {
        let rows = pnpm(br#"{"eslint":{"latest":"9"}}"#).unwrap();
        assert_eq!(rows[0].current, "missing");
    }
    #[test]
    fn mise_versions() {
        let rows = mise(br#"{"node":{"current":"20.1","latest":"20.2"}}"#).unwrap();
        assert_eq!(rows[0].candidate, "20.2");
    }
    #[test]
    fn brew_multiple_installs() {
        let rows=brew(br#"{"formulae":[{"name":"foo","installed_versions":["1","2"],"current_version":"3"}]}"#).unwrap();
        assert_eq!(rows[0].current, "1, 2");
        assert_eq!(rows[0].candidate, "3");
    }
    #[test]
    fn reject_invalid_reports() {
        for m in MANAGERS {
            assert!((m.parse)(b"not json").is_err());
        }
    }
}
