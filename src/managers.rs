mod brew;
mod mise;
mod npm;
mod pnpm;

use std::{io, process::Command, time::Duration};

pub struct Update {
    pub name: String,
    pub current: String,
    pub candidate: String,
}

type Rows = serde_json::Result<Vec<Update>>;

pub const MANAGERS: &[&dyn Manager] = &[&pnpm::Pnpm, &mise::Mise, &brew::Brew, &npm::Npm];

pub trait Manager: Sync {
    fn name(&self) -> &'static str;
    fn detect(&self) -> bool {
        true
    }
    fn query_args(&self, compatible: bool) -> &'static [&'static str];
    fn upgrade_args(&self) -> &'static [&'static str];
    fn parse(&self, data: &[u8]) -> Rows;
    fn outdated_exit(&self) -> Option<i32> {
        None
    }
    fn command(&self) -> Command {
        Command::new(self.name())
    }
}

impl dyn Manager + '_ {
    pub fn upgrade(&self, name: &str, apply: bool, timeout: Duration) -> io::Result<()> {
        if name.is_empty()
            || name.starts_with(['-', '.', '/'])
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"@/.:_+-".contains(&b))
        {
            return Err(io::Error::other("expected one literal package name"));
        }
        let rows = self.query(true, timeout)?;
        let mut matches = rows.iter().filter(|r| r.name == name);
        let row = matches
            .next()
            .ok_or_else(|| io::Error::other("no compatible update for this target"))?;
        if matches.next().is_some() || row.current == "missing" {
            return Err(io::Error::other("ambiguous or missing installation"));
        }
        println!("{name}: {} -> {} (candidate)", row.current, row.candidate);
        println!("{} {} {name}", self.name(), self.upgrade_args().join(" "));
        if !apply {
            return Ok(());
        }
        let status = self
            .command()
            .args(self.upgrade_args())
            .arg(name)
            .status()?;
        if !status.success() {
            return Err(io::Error::other(format!("upgrade failed: {status}")));
        }
        if self.query(true, timeout)?.iter().any(|r| r.name == name) {
            return Err(io::Error::other(
                "target still reported outdated after upgrade",
            ));
        }
        println!("{name}: no pending compatible update");
        Ok(())
    }

    pub fn check(&self, timeout: Duration) -> io::Result<Vec<Update>> {
        self.query(false, timeout)
    }

    fn query(&self, compatible: bool, timeout: Duration) -> io::Result<Vec<Update>> {
        let output = crate::check::run(self.command().args(self.query_args(compatible)), timeout)?;
        let parsed = self.parse(&output.stdout);
        let found = self
            .outdated_exit()
            .is_some_and(|code| output.status.code() == Some(code))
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

#[test]
fn reject_invalid_reports() {
    for manager in MANAGERS {
        assert!(manager.parse(b"not json").is_err());
    }
}
