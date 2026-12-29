use super::{Manager, Rows, Update};
use serde::Deserialize;
use std::collections::BTreeMap;
pub struct Mise;
impl Manager for Mise {
    fn name(&self) -> &'static str {
        "mise"
    }
    fn query_args(&self, _: bool) -> &'static [&'static str] {
        &["outdated", "--json"]
    }
    fn upgrade_args(&self) -> &'static [&'static str] {
        &["upgrade", "--no-prune"]
    }
    fn parse(&self, data: &[u8]) -> Rows {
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
}
#[test]
fn mise_versions() {
    let rows = Mise
        .parse(br#"{"node":{"current":"20.1","latest":"20.2"}}"#)
        .unwrap();
    assert_eq!(rows[0].candidate, "20.2");
}
