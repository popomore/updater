use std::{fs, process::Command};

#[test]
fn manager_settings_apply_to_all_commands() {
    let root = std::env::temp_dir().join(format!("updater-config-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let dir = root.join("updater");
    fs::create_dir(&dir).unwrap();
    let file = dir.join("config.toml");
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_updater"))
            .env("XDG_CONFIG_HOME", &root)
            .env("PATH", &root)
            .current_dir(&root)
            .args(args)
            .output()
            .unwrap()
    };
    assert_eq!(run(&["managers"]).stdout, b"pnpm\nmise\nbrew\nnpm\n");
    fs::write(&file, "[managers.brew]\nenabled = false").unwrap();
    assert_eq!(
        run(&["managers"]).stdout,
        b"pnpm\nmise\nbrew (disabled)\nnpm\n"
    );
    let auto = run(&["check"]);
    assert!(!String::from_utf8_lossy(&auto.stderr).contains("brew"));
    for args in [
        &["check", "brew"][..],
        &["upgrade", "brew", "foo"],
        &["upgrade", "brew", "foo", "--apply"],
    ] {
        let output = run(args);
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("disabled"));
    }
    for invalid in [
        "[managers.bre]\nenabled=false",
        "[managers.brew]\nenabled=true\nenable=false",
        "[broken",
    ] {
        fs::write(&file, invalid).unwrap();
        assert_eq!(run(&["check"]).status.code(), Some(2));
        assert!(run(&["--help"]).status.success());
    }
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
    fs::remove_dir(root).unwrap();
}
