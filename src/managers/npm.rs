use super::{Manager, Rows, Update};
use serde::Deserialize;
use std::collections::BTreeMap;

pub struct Npm;
impl Manager for Npm {
    fn name(&self) -> &'static str {
        "npm"
    }
    fn query_args(&self, _: bool) -> &'static [&'static str] {
        &["outdated", "--global", "--json"]
    }
    fn upgrade_args(&self) -> &'static [&'static str] {
        &["update", "--global", "--ignore-scripts"]
    }
    fn outdated_exit(&self) -> Option<i32> {
        Some(1)
    }
    fn parse(&self, data: &[u8]) -> Rows {
        #[derive(Deserialize)]
        struct Package {
            current: String,
            wanted: String,
        }
        let packages: BTreeMap<String, Package> = serde_json::from_slice(data)?;
        Ok(packages
            .into_iter()
            .filter(|(_, p)| p.current != p.wanted)
            .map(|(name, p)| Update {
                name,
                current: p.current,
                candidate: p.wanted,
            })
            .collect())
    }
}
#[test]
fn npm_uses_wanted_not_latest() {
    let rows = Npm
        .parse(br#"{"@org/tool":{"current":"1","wanted":"2","latest":"3"}}"#)
        .unwrap();
    assert_eq!(rows[0].name, "@org/tool");
    assert_eq!(rows[0].candidate, "2");
}
