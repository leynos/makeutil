//! Black-box process contract tests for the public executable.

mod common;

use std::io::Write as _;

use assert_cmd::Command;
use camino::Utf8Path;
use common::MockSourceReader;
use makeutil::adapters::{
    cli::{ProcessCapabilities, run_from, run_from_with_reader},
    source::MAX_SOURCE_BYTES,
};
use rstest::{fixture, rstest};

#[fixture]
fn makeutil_command() -> Command {
    let binary = assert_cmd::cargo::cargo_bin!("makeutil");
    Command::new(binary)
}

#[rstest]
fn complete_path_emits_one_json_document(mut makeutil_command: Command) {
    let output = makeutil_command
        .args(["parse", "tests/fixtures/makefiles/all-facts.mk"])
        .output()
        .expect("binary should run");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, [] as [u8; 0]);
    assert_eq!(output.stdout.last(), Some(&b'\n'));
    let document: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout should be JSON");
    assert_eq!(
        document
            .get("schema_version")
            .and_then(serde_json::Value::as_u64),
        Some(1)
    );
}

#[rstest]
fn bare_export_path_emits_export_facts(mut makeutil_command: Command) {
    let output = makeutil_command
        .args(["parse", "tests/fixtures/makefiles/bare-export-cli.mk"])
        .output()
        .expect("binary should run");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, [] as [u8; 0]);
    let document: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout should be JSON");
    assert_eq!(
        document
            .get("schema_version")
            .and_then(serde_json::Value::as_u64),
        Some(1),
    );
    let variables = document
        .get("variables")
        .and_then(serde_json::Value::as_array)
        .expect("report should contain a variables array");
    assert_eq!(variables.len(), 4);
    let export_names = variables
        .iter()
        .filter(|variable| {
            variable.get("operator") == Some(&serde_json::Value::String(String::new()))
                && variable.get("exported") == Some(&serde_json::Value::Bool(true))
                && variable.get("define_block") == Some(&serde_json::Value::Bool(false))
                && variable
                    .get("raw_value")
                    .and_then(serde_json::Value::as_str)
                    == Some("")
        })
        .filter_map(|variable| variable.get("name").and_then(serde_json::Value::as_str))
        .collect::<Vec<_>>();
    assert_eq!(export_names, ["FOO", "BAR"]);
}

/// The executable parses an `unexport` directive completely: exit 0, no
/// stderr, and a valueless directive fact with `exported` false, rather than
/// the misread rule and misplaced diagnostics of earlier releases.
#[rstest]
fn unexport_path_emits_unexported_directive_facts(mut makeutil_command: Command) {
    let output = makeutil_command
        .args([
            "parse",
            "tests/fixtures/makefiles/unexport-after-conditional.mk",
        ])
        .output()
        .expect("binary should run");

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, [] as [u8; 0]);
    let document: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout should be JSON");
    assert_eq!(
        document
            .get("schema_version")
            .and_then(serde_json::Value::as_u64),
        Some(1),
    );
    assert_eq!(
        document
            .pointer("/parse/status")
            .and_then(serde_json::Value::as_str),
        Some("complete"),
    );
    let variables = document
        .get("variables")
        .and_then(serde_json::Value::as_array)
        .expect("report should contain a variables array");
    let unexported_names = variables
        .iter()
        .filter(|variable| {
            variable.get("operator") == Some(&serde_json::Value::String(String::new()))
                && variable.get("exported") == Some(&serde_json::Value::Bool(false))
                && variable.get("define_block") == Some(&serde_json::Value::Bool(false))
                && variable
                    .get("raw_value")
                    .and_then(serde_json::Value::as_str)
                    == Some("")
        })
        .filter_map(|variable| variable.get("name").and_then(serde_json::Value::as_str))
        .collect::<Vec<_>>();
    assert_eq!(unexported_names, ["DOC_FLAGS"]);
    let rule_count = document
        .get("rules")
        .and_then(serde_json::Value::as_array)
        .map(Vec::len);
    assert_eq!(
        rule_count,
        Some(1),
        "no rule may be invented for `unexport`"
    );
}

#[rstest]
fn recovered_path_exits_one_with_json(mut makeutil_command: Command) {
    let output = makeutil_command
        .args(["parse", "tests/fixtures/makefiles/recovered.mk"])
        .output()
        .expect("binary should run");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stderr, [] as [u8; 0]);
    let document: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("stdout should be JSON");
    assert_eq!(
        document
            .pointer("/parse/status")
            .and_then(serde_json::Value::as_str),
        Some("recovered")
    );
}

#[rstest]
#[case(&["parse", "-"][..], "--stdin-filename")]
#[case(&["parse"][..], "Usage:")]
#[case(
    &["parse", "--stdin-filename", "Makefile", "ordinary.mk"][..],
    "only valid when PATH is -"
)]
fn invalid_invocation_exits_two(
    mut makeutil_command: Command,
    #[case] arguments: &[&str],
    #[case] expected_detail: &str,
) {
    let output = makeutil_command
        .args(arguments)
        .output()
        .expect("binary should run");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert!(output.stderr.starts_with(b"makeutil: cli:"));
    assert!(String::from_utf8_lossy(&output.stderr).contains(expected_detail));
}

#[rstest]
fn help_uses_clap_display_stream(mut makeutil_command: Command) {
    let output = makeutil_command
        .arg("--help")
        .output()
        .expect("binary should run");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&output.stdout).contains("Usage:"));
    assert!(serde_json::from_slice::<serde_json::Value>(&output.stdout).is_err());
}

#[rstest]
fn version_uses_clap_display_stream(mut makeutil_command: Command) {
    let output = makeutil_command
        .arg("--version")
        .output()
        .expect("binary should run");
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(output.stderr, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&output.stdout).contains(env!("CARGO_PKG_VERSION")));
    assert!(serde_json::from_slice::<serde_json::Value>(&output.stdout).is_err());
}

#[rstest]
fn hostile_source_is_inert(mut makeutil_command: Command) {
    let temporary = tempfile::tempdir().expect("temporary directory should exist");
    let shell_sentinel = temporary.path().join("shell-sentinel");
    let file_sentinel = temporary.path().join("file-sentinel");
    let assignment_sentinel = temporary.path().join("assignment-sentinel");
    let recipe_sentinel = temporary.path().join("recipe-sentinel");
    let source = format!(
        concat!(
            "SHELL := $(shell touch {})\n",
            "FILE := $(file >{},created)\n",
            "ASSIGNMENT != touch {}\n",
            "all:\n\ttouch {}\n",
        ),
        shell_sentinel.display(),
        file_sentinel.display(),
        assignment_sentinel.display(),
        recipe_sentinel.display(),
    );
    let output = makeutil_command
        .args(["parse", "--stdin-filename", "Makefile", "-"])
        .write_stdin(source)
        .output()
        .expect("binary should run");
    assert_eq!(output.status.code(), Some(0));
    for sentinel in [
        shell_sentinel,
        file_sentinel,
        assignment_sentinel,
        recipe_sentinel,
    ] {
        assert!(
            !sentinel.exists(),
            "{} should not exist",
            sentinel.display()
        );
    }
}

#[rstest]
fn include_paths_are_not_opened_and_caller_path_spelling_is_preserved() {
    let caller_path = "./fixtures/../caller.mk";
    let mut source_reader = MockSourceReader::new();
    source_reader
        .expect_open()
        .withf(move |path| path == Utf8Path::new(caller_path))
        .times(1)
        .returning(|_| {
            Ok(Box::new(std::io::Cursor::new(
                b"include absent.mk\ninclude $(CONFIG_DIR)/dynamic.mk\nall:\n".as_slice(),
            )))
        });
    let mut stdin = std::io::empty();
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let capabilities =
        ProcessCapabilities::new(&mut stdin, &mut stdout, &mut stderr, &source_reader);

    let outcome = run_from_with_reader(["makeutil", "parse", caller_path], capabilities);

    assert_eq!(outcome.exit_code, 0);
    assert_eq!(stderr, [] as [u8; 0]);
    let document: serde_json::Value =
        serde_json::from_slice(&stdout).expect("stdout should be JSON");
    assert_eq!(
        document
            .pointer("/source/path")
            .and_then(serde_json::Value::as_str),
        Some(caller_path)
    );
    assert_eq!(
        document
            .get("includes")
            .and_then(serde_json::Value::as_array)
            .map(Vec::len),
        Some(2)
    );
}

#[rstest]
fn environment_and_config_cannot_supply_parse_arguments(mut makeutil_command: Command) {
    let temporary = tempfile::tempdir().expect("temporary directory should exist");
    let mut config = tempfile::NamedTempFile::new_in(temporary.path())
        .expect("configuration fixture should be created");
    config
        .write_all(b"path = \"from-config.mk\"\nstdin_filename = \"config-logical.mk\"\n")
        .expect("configuration fixture should be written");

    let output = makeutil_command
        .current_dir(temporary.path())
        .env("MAKEUTIL_PARSE_PATH", "from-environment.mk")
        .env("MAKEUTIL_PARSE_STDIN_FILENAME", "environment-logical.mk")
        .env("MAKEUTIL_PARSE_CONFIG_PATH", config.path())
        .arg("parse")
        .output()
        .expect("binary should run");

    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&output.stderr).contains("<PATH>"));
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

#[rstest]
fn control_characters_cannot_inject_stderr_lines() {
    let logical_path = "logical.mk\nforged\t\u{1b}\u{85}";
    let mut stdin = std::io::repeat(b'x');
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();

    let outcome = run_from(
        ["makeutil", "parse", "--stdin-filename", logical_path, "-"],
        &mut stdin,
        &mut stdout,
        &mut stderr,
    );

    assert_eq!(outcome.exit_code, 2);
    assert_eq!(stdout, [] as [u8; 0]);
    assert_eq!(
        String::from_utf8(stderr).expect("stderr should be UTF-8"),
        format!(
            "makeutil: source-too-large: source logical.mk\\nforged\\t\\u{{1b}}\\u{{85}} exceeds \
             the {MAX_SOURCE_BYTES}-byte limit\n"
        )
    );
}

#[rstest]
fn invalid_utf8_is_a_fatal_source_error(mut makeutil_command: Command) {
    let mut source = tempfile::NamedTempFile::new().expect("temporary file should exist");
    source
        .write_all(&[0xff])
        .expect("fixture bytes should be written");
    let path = source
        .path()
        .to_str()
        .expect("temporary path should be UTF-8");
    let output = makeutil_command
        .args(["parse", path])
        .output()
        .expect("binary should run");
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(output.stdout, [] as [u8; 0]);
    assert!(String::from_utf8_lossy(&output.stderr).contains("makeutil: source-utf8:"));
}
