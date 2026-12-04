//! Contract tests for explicit-only command-line extraction.

use clap::{CommandFactory as _, FromArgMatches as _};
use ortho_config::CliValueExtractor as _;
use rstest::rstest;
use serde_json::{Value, json};

use super::{Cli, ParseArgs};

/// Parse `arguments` through the production command tree and return the
/// object `OrthoConfig` treats as explicitly supplied.
fn extract_explicit(arguments: &[&str]) -> Value {
    let matches = Cli::command()
        .try_get_matches_from(arguments)
        .expect("the test arguments should parse");
    let parse_matches = matches
        .subcommand_matches("parse")
        .expect("the parse subcommand should match");
    let parsed =
        ParseArgs::from_arg_matches(parse_matches).expect("the parse arguments should deserialize");
    parsed
        .extract_user_provided(parse_matches)
        .expect("explicit extraction should succeed")
}

#[rstest]
fn explicit_path_is_extracted_without_an_absent_stdin_filename() {
    assert_eq!(
        extract_explicit(&["makeutil", "parse", "Makefile"]),
        json!({"path": "Makefile"})
    );
}

#[rstest]
fn explicit_stdin_filename_is_extracted_verbatim() {
    assert_eq!(
        extract_explicit(&["makeutil", "parse", "--stdin-filename", "logical.mk", "-"]),
        json!({"stdin_filename": "logical.mk", "path": "-"})
    );
}

#[rstest]
fn extracted_object_deserializes_into_parse_arguments() {
    let extracted = extract_explicit(&["makeutil", "parse", "Makefile"]);
    let arguments: ParseArgs =
        serde_json::from_value(extracted).expect("the extracted object should deserialize");

    assert_eq!(arguments.path, "Makefile");
    assert_eq!(arguments.stdin_filename, None);
}
