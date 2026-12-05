//! Process contract tests for ambient-source isolation.

use std::io::Write as _;

use assert_cmd::Command;
use rstest::{fixture, rstest};

#[fixture]
fn makeutil_command() -> Command {
    let binary = assert_cmd::cargo::cargo_bin!("makeutil");
    Command::new(binary)
}

/// Explicit arguments win even when the environment and a configuration file
/// name different values: the extraction path never reads either layer.
#[rstest]
fn explicit_cli_arguments_ignore_environment_and_configuration(mut makeutil_command: Command) {
    let temporary = tempfile::tempdir().expect("temporary directory should exist");
    let mut config = tempfile::NamedTempFile::new_in(temporary.path())
        .expect("configuration fixture should be created");
    config
        .write_all(b"path = \"from-config.mk\"\nstdin_filename = \"config-logical.mk\"\n")
        .expect("configuration fixture should be written");
    let mut source = tempfile::NamedTempFile::new_in(temporary.path())
        .expect("source fixture should be created");
    source
        .write_all(b"all:\n")
        .expect("source fixture should be written");
    let source_path = source
        .path()
        .to_str()
        .expect("source fixture path should be UTF-8");

    let output = makeutil_command
        .current_dir(temporary.path())
        .env("MAKEUTIL_PARSE_PATH", "from-environment.mk")
        .env("MAKEUTIL_PARSE_STDIN_FILENAME", "environment-logical.mk")
        .env("MAKEUTIL_PARSE_CONFIG_PATH", config.path())
        .args(["parse", source_path])
        .output()
        .expect("binary should run");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, [] as [u8; 0]);
    let document: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout should be JSON");
    assert_eq!(
        document
            .pointer("/source/path")
            .and_then(serde_json::Value::as_str),
        Some(source_path),
        "the explicit path must win over every ambient source"
    );
}

/// The logical stdin name is command-line-only; an environment variable that
/// names one cannot satisfy the flag requirement.
#[rstest]
fn stdin_filename_cannot_come_from_environment(mut makeutil_command: Command) {
    let output = makeutil_command
        .env("MAKEUTIL_PARSE_STDIN_FILENAME", "environment-logical.mk")
        .args(["parse", "-"])
        .write_stdin("all:\n")
        .output()
        .expect("binary should run");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("--stdin-filename is required when PATH is -")
    );
}

/// A configuration file cannot supply the logical stdin name either.
#[rstest]
fn stdin_filename_cannot_come_from_configuration(mut makeutil_command: Command) {
    let temporary = tempfile::tempdir().expect("temporary directory should exist");
    let mut config = tempfile::NamedTempFile::new_in(temporary.path())
        .expect("configuration fixture should be created");
    config
        .write_all(b"stdin_filename = \"config-logical.mk\"\n")
        .expect("configuration fixture should be written");

    let output = makeutil_command
        .env("MAKEUTIL_PARSE_CONFIG_PATH", config.path())
        .args(["parse", "-"])
        .write_stdin("all:\n")
        .output()
        .expect("binary should run");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("--stdin-filename is required when PATH is -")
    );
}
