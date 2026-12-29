#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn explicit_apply_and_postcheck() {
    let dir = std::env::temp_dir().join(format!("updater-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let bin = dir.join("pnpm");
    fs::write(
        &bin,
        r#"#!/bin/sh
case "$*" in
  'outdated --format json --compatible')
    if [ -f updated ] && [ "$STALE" = no ]; then echo '{}'; exit 0; fi
    echo '{"foo":{"current":"1","latest":"2"}}'; exit 1;;
  'update --ignore-scripts foo') echo yes > updated;;
  *) exit 2;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
    let run = |args: &[&str], stale: &str| {
        Command::new(env!("CARGO_BIN_EXE_updater"))
            .current_dir(&dir)
            .env("PATH", &dir)
            .env("XDG_CONFIG_HOME", &dir)
            .env("STALE", stale)
            .args(["upgrade", "pnpm"])
            .args(args)
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(run(&["foo"], "no"));
    for invalid in ["*", "--latest", "bar"] {
        assert!(!run(&[invalid, "--apply"], "no"));
    }
    assert!(!dir.join("updated").exists());
    assert!(!run(&["foo", "--apply"], "yes"));
    assert!(dir.join("updated").exists());
    fs::remove_file(dir.join("updated")).unwrap();
    assert!(run(&["foo", "--apply"], "no"));
    fs::remove_file(dir.join("updated")).unwrap();
    fs::remove_file(bin).unwrap();
    fs::remove_dir(dir).unwrap();
}
