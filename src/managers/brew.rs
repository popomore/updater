use super::{Manager, Rows, Update};
use serde::Deserialize;
use std::process::Command;

pub struct Brew;
impl Manager for Brew {
    fn name(&self) -> &'static str {
        "brew"
    }
    fn query_args(&self, _: bool) -> &'static [&'static str] {
        &["outdated", "--json=v2", "--formula"]
    }
    fn upgrade_args(&self) -> &'static [&'static str] {
        &["upgrade", "--formula"]
    }
    fn command(&self) -> Command {
        let mut cmd = Command::new(self.name());
        cmd.env("HOMEBREW_NO_AUTO_UPDATE", "1");
        cmd
    }
    fn parse(&self, data: &[u8]) -> Rows {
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
}
#[test]
fn brew_multiple_installs() {
    let rows=Brew.parse(br#"{"formulae":[{"name":"foo","installed_versions":["1","2"],"current_version":"3"}]}"#).unwrap();
    assert_eq!(rows[0].current, "1, 2");
    assert_eq!(rows[0].candidate, "3");
}
