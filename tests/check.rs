#![cfg(unix)]
use std::{fs, os::unix::fs::PermissionsExt, path::Path, process::Command};

fn stub(root: &Path, name: &str, body: &str) {
    let file = root.join(name);
    fs::write(&file, format!("#!/bin/sh\n{body}\n")).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(0o700)).unwrap();
}

fn check(root: &Path, seconds: u32) -> std::process::Output {
    fs::create_dir_all(root.join("updater")).unwrap();
    fs::write(
        root.join("updater/config.toml"),
        format!("check_timeout_secs = {seconds}"),
    )
    .unwrap();
    Command::new(env!("CARGO_BIN_EXE_updater"))
        .arg("check")
        .current_dir(root)
        .env("PATH", root)
        .env("XDG_CONFIG_HOME", root)
        .output()
        .unwrap()
}

#[test]
fn overlaps_checks_and_reports_in_registry_order() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    stub(
        root,
        "mise",
        "until test -f ready; do /bin/sleep 0.05; done; echo '{}'",
    );
    stub(root, "npm", ": > ready; echo '{}'");
    let result = check(root, 3);
    assert!(result.status.success(), "{result:?}");
    assert_eq!(result.stdout, b"mise: 0 outdated\nnpm: 0 outdated\n");
}

#[test]
fn timeout_and_failure_preserve_success() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    stub(root, "mise", "/bin/sleep 10");
    stub(root, "brew", "echo offline >&2; exit 2");
    stub(root, "npm", "echo '{}'");
    let start = std::time::Instant::now();
    let result = check(root, 1);
    assert!(start.elapsed().as_secs() < 5);
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(result.stdout, b"npm: 0 outdated\n");
    let errors = String::from_utf8(result.stderr).unwrap();
    assert!(errors.contains("mise: check timed out after 1s"));
    assert!(errors.contains("offline"));
}

#[test]
fn rejects_zero_before_launch() {
    let dir = tempfile::tempdir().unwrap();
    stub(dir.path(), "npm", ": > launched");
    assert_eq!(check(dir.path(), 0).status.code(), Some(2));
    assert!(!dir.path().join("launched").exists());
}
