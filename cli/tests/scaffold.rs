use std::process::Command;

#[test]
fn unsupported_operations_fail_closed() {
    for args in [vec![], vec!["sample.atto"], vec!["--unknown"], vec!["--help", "sample.atto"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_atto-check")).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
        assert!(String::from_utf8_lossy(&out.stderr).contains("no action taken"));
    }
}

#[test]
fn help_and_version_identify_scaffold() {
    let help = Command::new(env!("CARGO_BIN_EXE_atto-check")).arg("--help").output().unwrap();
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("unavailable"));
    let version = Command::new(env!("CARGO_BIN_EXE_atto-check")).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(String::from_utf8_lossy(&version.stdout).trim(), concat!("atto-check ", env!("CARGO_PKG_VERSION")));
}
