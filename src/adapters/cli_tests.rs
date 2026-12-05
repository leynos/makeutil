//! Contract tests for explicit-only command-line extraction.

use std::ffi::OsString;

use clap::{CommandFactory as _, FromArgMatches as _};
use ortho_config::CliValueExtractor as _;
use proptest::prelude::*;
use rstest::rstest;
use serde_json::{Value, json};

use super::{Cli, ParseArgs};

/// Parse `arguments` through the production command tree and return the
/// object `OrthoConfig` treats as explicitly supplied.
fn extract_explicit<I, T>(arguments: I) -> Value
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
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
        extract_explicit(["makeutil", "parse", "Makefile"]),
        json!({"path": "Makefile"})
    );
}

#[rstest]
fn explicit_stdin_filename_is_extracted_verbatim() {
    assert_eq!(
        extract_explicit(["makeutil", "parse", "--stdin-filename", "logical.mk", "-"]),
        json!({"stdin_filename": "logical.mk", "path": "-"})
    );
}

#[rstest]
fn extracted_object_deserializes_into_parse_arguments() {
    let extracted = extract_explicit(["makeutil", "parse", "Makefile"]);
    let arguments: ParseArgs =
        serde_json::from_value(extracted).expect("the extracted object should deserialize");

    assert_eq!(arguments.path, "Makefile");
    assert_eq!(arguments.stdin_filename, None);
}

proptest! {
    /// Explicit values survive extraction unchanged for arbitrary inputs.
    #[test]
    fn extraction_preserves_arbitrary_explicit_values(
        path in "[A-Za-z0-9_./][A-Za-z0-9_./-]{0,63}",
        stdin_filename in proptest::option::of("[A-Za-z0-9_./][A-Za-z0-9_./-]{0,63}"),
    ) {
        let mut arguments = vec!["makeutil".to_owned(), "parse".to_owned()];
        if let Some(name) = &stdin_filename {
            arguments.push("--stdin-filename".to_owned());
            arguments.push(name.clone());
        }
        arguments.push(path.clone());

        let extracted = extract_explicit(arguments.iter().cloned());
        let mut expected = serde_json::Map::new();
        expected.insert("path".to_owned(), Value::String(path));
        if let Some(name) = stdin_filename {
            expected.insert("stdin_filename".to_owned(), Value::String(name));
        }
        prop_assert_eq!(extracted, Value::Object(expected));
    }
}
