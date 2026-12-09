use std::path::Path;
use std::process::Command;

#[test]
fn ignore_case_controls_cli_output() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let mut command = Command::new(env!("CARGO_BIN_EXE_minigrep"));
    command.arg("[PACKAGE]").arg(manifest);

    let case_sensitive = command.env_remove("IGNORE_CASE").output().unwrap();
    assert!(case_sensitive.status.success());
    assert!(case_sensitive.stdout.is_empty());

    let case_insensitive = command.env("IGNORE_CASE", "1").output().unwrap();
    assert!(case_insensitive.status.success());
    assert_eq!(case_insensitive.stdout, b"[package]\n");
}
