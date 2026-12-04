# OrthoConfig v0.12.0 migration applicability

This document records how each section of the OrthoConfig migration guides
applies to `makeutil`. It supports the upgrade from OrthoConfig v0.8.0 to
v0.12.0 and is the durable record of the behavioural review. The imported
guides themselves are at `docs/ortho-config-v0-9-0-migration-guide.md`,
`docs/ortho-config-v0-10-0-migration-guide.md`,
`docs/ortho-config-v0-11-0-migration-guide.md`, and
`docs/ortho-config-v0-12-0-migration-guide.md`.

Dispositions mean:

- **Applies**: makeutil needs a code, configuration, or verification change.
- **Reviewed**: the change touches a mechanism makeutil uses, but analysis and
  tests show no action is required.
- **Not used**: makeutil does not use the affected feature at all.

## Why layered loading does not apply

`makeutil parse` intentionally accepts its arguments only from the command line.
`src/adapters/cli.rs` parses with Clap and then calls
`ParseArgs::extract_user_provided`, which returns only values whose Clap
`ValueSource` is `CommandLine`. The application never calls a derived `load`,
`load_from_iter`, discovery, profile, or subcommand-merge entry point, and it
never composes defaults, file, or environment layers. Environment variables and
configuration files therefore cannot supply `path`, `--stdin-filename`, or any
other parse argument.

That design makes most layered-configuration sections of the migration guides
inapplicable. The explicit-extraction path itself is covered by the unit tests
in `src/adapters/cli_tests.rs` and the process-level tests in
`tests/cli_e2e.rs`.

## v0.8.0 to v0.9.0

| Section                                    | Disposition | Reason                                                                                                                      |
| ------------------------------------------ | ----------- | --------------------------------------------------------------------------------------------------------------------------- |
| Update dependency versions                 | Applies     | `ortho_config` moves to 0.12.0; the derive is re-exported, so no direct macro requirement exists.                           |
| Handle failed discovery explicitly         | Not used    | `ConfigDiscovery` is never constructed.                                                                                     |
| Review YAML files and feature selection    | Not used    | The `yaml` feature is not enabled and no YAML file is read.                                                                 |
| Expect clearer inheritance errors          | Not used    | No `extends` chain is loaded.                                                                                               |
| Adopt hermetic discovery tests             | Not used    | No discovery test exists or is needed.                                                                                      |
| Declare discovery beside the configuration | Not used    | The `discovery(...)` attribute is not used.                                                                                 |
| Complete documentation for subcommands     | Not used    | The application has one Clap subcommand and does not derive documentation metadata.                                         |
| Localize the whole parse path              | Not used    | No localizer, Fluent catalogue, or localized parser is used.                                                                |
| Use dependency aliases and re-exports      | Reviewed    | The dependency uses its canonical name, so no `crate = "..."` attribute is needed; re-exports are irrelevant to this crate. |
| Observe discovery safely                   | Not used    | No discovery or metrics feature is enabled.                                                                                 |
| Add agent-facing context when useful       | Not used    | The application does not generate agent context.                                                                            |
| Do not depend on proposed errors           | Reviewed    | The application matches only its own `ParseApplicationError` and `SourceReadError` types, not `OrthoError` variants.        |

_Table 1: v0.8.0 to v0.9.0 applicability._

## v0.9.0 to v0.10.0

| Section                                          | Disposition | Reason                                                                                                                                           |
| ------------------------------------------------ | ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| Update dependency versions                       | Applies     | Covered by the 0.12.0 bump.                                                                                                                      |
| Expect explicit CLI values to win                | Reviewed    | The change affects derived layered loading. makeutil already uses only explicit CLI values, and the unit test pins that explicit values survive. |
| Re-key Fluent catalogues for IR 2.0              | Not used    | No Fluent catalogue or documentation IR consumer exists.                                                                                         |
| Update `AgentContext` and `DocMetadata` literals | Not used    | Neither type is constructed.                                                                                                                     |
| Review boolean flag spellings                    | Not used    | makeutil has no boolean flags.                                                                                                                   |
| Named profiles                                   | Not used    | No `profiles` declaration or `--profile` flag exists.                                                                                            |
| Stacked configuration scopes                     | Not used    | No discovery policy is built.                                                                                                                    |
| Injected environment sources                     | Not used    | No environment layer is loaded; binary tests isolate environment changes in child processes.                                                     |
| Infer parser-faithful string defaults            | Reviewed    | `cli_default_as_absent` is used, but `stdin_filename` has no Clap default, so no default is inferred and behaviour is unchanged.                 |
| Agent-native behaviour metadata and policy       | Not used    | No `behaviour(...)` declaration or policy check exists.                                                                                          |
| Cargo external-subcommand helper                 | Not used    | `makeutil` is not a Cargo subcommand.                                                                                                            |
| Standalone localization runtime                  | Not used    | No localization runtime is needed.                                                                                                               |

_Table 2: v0.9.0 to v0.10.0 applicability._

## v0.10.0 to v0.11.0

| Section                                            | Disposition | Reason                                                                                                                             |
| -------------------------------------------------- | ----------- | ---------------------------------------------------------------------------------------------------------------------------------- |
| Update dependency versions                         | Applies     | Covered by the 0.12.0 bump.                                                                                                        |
| Name `renderer` in documentation-IR literals       | Not used    | No documentation IR is built.                                                                                                      |
| Supply a renderer contract on `AgentCommand`       | Not used    | No agent command is built.                                                                                                         |
| Review generated renderer metadata                 | Not used    | No generated metadata or agent-context snapshot exists.                                                                            |
| Optionally declare how a command renders           | Not used    | No `renderer(...)` declaration exists.                                                                                             |
| Collect bridge-cache metrics from the CLI          | Not used    | `cargo-orthohelp` is not used.                                                                                                     |
| Run test subprocesses through shared helpers       | Not used    | Tests use `assert_cmd` and the standard process API; the OrthoConfig test-helper crate is not a dependency.                        |
| Replace Figment Jail helpers with injected sources | Not used    | No Figment Jail helper is used.                                                                                                    |
| Stop changing the process in tests                 | Reviewed    | Already enforced: `clippy.toml` forbids `std::env::set_var`, `remove_var`, and `set_current_dir`; binary tests use `Command::env`. |
| Load with one injected environment                 | Not used    | No derived loader is called.                                                                                                       |

_Table 3: v0.10.0 to v0.11.0 applicability._

## v0.11.0 to v0.12.0

| Section                                                     | Disposition | Reason                                                                                                                                                                       |
| ----------------------------------------------------------- | ----------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Update dependencies                                         | Applies     | `ortho_config` moves to 0.12.0; `ortho_config_macros` follows transitively.                                                                                                  |
| Check nested environment keys                               | Not used    | `CsvEnv` is never constructed and no environment layer is merged.                                                                                                            |
| Review CLI and key precedence                               | Reviewed    | Collection aliases, append ordering, and null resets belong to derived layering. makeutil extracts explicit scalars only; the unit test pins presence and absence.           |
| Handle missing required values                              | Not used    | `OrthoError::MissingRequiredValues` comes from derived loaders. Clap rejects a missing positional before extraction, and the process test pins the exit code and diagnostic. |
| Update subcommand bounds                                    | Not used    | No typed `load_and_merge_subcommand_for*` helper or `SubcmdConfigMerge` wrapper exists.                                                                                      |
| Check explicit configuration selectors                      | Not used    | No configuration discovery or selector is used.                                                                                                                              |
| Review Windows path shapes on an injected working directory | Not used    | No injected working directory, discovery, or Windows path handling is used.                                                                                                  |
| Optionally check very deep `extends` chains                 | Not used    | No `extends` chain is loaded.                                                                                                                                                |
| Correct nested `cli(...)` keys and review CLI spellings     | Reviewed    | No nested `cli(...)` group or spelling opt-out exists; the build proves the used attributes remain valid.                                                                    |
| Update metadata construction                                | Not used    | No `DocMetadata`, `FieldMetadata`, or `ProfilesDeclaration` literal exists.                                                                                                  |
| Update roff helper calls                                    | Not used    | `cargo-orthohelp` and its roff helpers are not used.                                                                                                                         |
| Review generated documentation                              | Not used    | The project generates no man pages, agent context, or documentation IR.                                                                                                      |
| Give one environment field its own value parser             | Not used    | No `CsvEnv` provider is composed.                                                                                                                                            |
| Declare structured output and exit classes                  | Not used    | Exit classes are an application contract documented in `docs/users-guide.md`; no OrthoConfig metadata declares them.                                                         |
| Protect profile field values in generated documentation     | Not used    | No profile metadata is generated.                                                                                                                                            |
| Validate skill manifests against commands                   | Not used    | No skill manifest is shipped.                                                                                                                                                |
| Use the Cargo subcommand template                           | Not used    | `makeutil` is not a Cargo subcommand.                                                                                                                                        |
| Choose whether Fluent adds Unicode isolation marks          | Not used    | No Fluent localizer is used.                                                                                                                                                 |

_Table 4: v0.11.0 to v0.12.0 applicability._

## Residual review

The migration does not adopt profiles, stacked scopes, injected sources,
per-field environment parsers, structured-output metadata, agent context, or
localization. Those capabilities have no consumer in this application, so
adopting them would add an unexercised contract. Revisit this decision only
when a makeutil feature needs one of them.
