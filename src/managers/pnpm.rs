use super::{Manager, Rows, Update};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};
pub struct Pnpm;
impl Manager for Pnpm {
    fn name(&self) -> &'static str {
        "pnpm"
    }
    fn detect(&self) -> bool {
        Path::new("pnpm-lock.yaml").is_file()
    }
    fn query_args(&self, compatible: bool) -> &'static [&'static str] {
        if compatible {
            &["outdated", "--format", "json", "--compatible"]
        } else {
            &["outdated", "--format", "json"]
        }
    }
    fn upgrade_args(&self) -> &'static [&'static str] {
        &["update", "--ignore-scripts"]
    }
    fn outdated_exit(&self) -> Option<i32> {
        Some(1)
    }
    fn parse(&self, data: &[u8]) -> Rows {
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
}
#[test]
fn pnpm_missing_install() {
    let rows = Pnpm.parse(br#"{"eslint":{"latest":"9"}}"#).unwrap();
    assert_eq!(rows[0].current, "missing");
}
