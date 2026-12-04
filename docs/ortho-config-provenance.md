# OrthoConfig imported documentation provenance

This document records the provenance of the OrthoConfig reference material
imported into `docs/`. The imported files are upstream documents copied byte
for byte; do not edit them locally. Re-import them from a released tag and
update this record instead.

## Imported release

- Upstream repository: `ortho-config` in the `leynos` GitHub organization
- Annotated tag: `v0.12.0`
- Tag object: `33317381aeab22b4639aa1733658b1c23e2baa2a`
- Tagged commit: `00d273c3bf3fa0b8009195c67be354df907c4a41`
- Imported on: 2026-12-04
- Verification: every destination file matched the SHA-256 digest published
  for the tagged commit before it was committed.

| Upstream source                   | Local destination                  | SHA-256                                                            |
| --------------------------------- | ---------------------------------- | ------------------------------------------------------------------ |
| `docs/users-guide.md`             | `docs/ortho-config-users-guide.md` | `cf9bfb6f8d1b51a6153cca43d1c3b11d1ce9078a62e1163e7d889772bd5e7eaf` |
| `docs/v0-9-0-migration-guide.md`  | `docs/v0-9-0-migration-guide.md`   | `c174c424f91c055201d6a8ec644b0a3b2c7aa681ffbd052d9d6152d78eb2f49d` |
| `docs/v0-10-0-migration-guide.md` | `docs/v0-10-0-migration-guide.md`  | `b5331aa6cfcc07b3dcd188c620db98d0a1a1f13b0c8ef96d88913d701bca25bf` |
| `docs/v0-11-0-migration-guide.md` | `docs/v0-11-0-migration-guide.md`  | `b19d19d05c644829585e5e78f7972d7d68487ff35501695890ea4fddad5f98da` |
| `docs/v0-12-0-migration-guide.md` | `docs/v0-12-0-migration-guide.md`  | `1df1d8a62835f0208af65ea88121fb4c6a8a2c174bfe1e8a679077a9d77447e1` |

_Table 1: Imported files and their verified digests._

Verify a destination with:

```shell
sha256sum docs/ortho-config-users-guide.md \
  docs/v0-9-0-migration-guide.md docs/v0-10-0-migration-guide.md \
  docs/v0-11-0-migration-guide.md docs/v0-12-0-migration-guide.md
```

## Retained historical guide

`docs/ortho-config-v0-8-0-users-guide.md` is the user's guide imported for the
v0.8.0-era implementation. It is retained unchanged for history and is
superseded by `docs/ortho-config-users-guide.md`. Its upstream links continue
to point at the upstream repository; do not treat them as current makeutil
guidance.

## Corrections to imported text

The imports preserve upstream bytes, including statements that later inspection
showed to be inaccurate or inconsistent. Record corrections here rather than
editing an imported file.

- The v0.9.0 migration guide describes `SaphyrYaml` backed by `serde-saphyr` as
  a new provider. The upstream v0.8.0 manifest and source already used both, so
  read the section as describing the exposed provider rather than a dependency
  that first appeared in v0.9.0.
- Section 3 of the v0.9.0 guide also presents YAML 1.2 booleans and
  duplicate-key rejection as new. The published v0.8.0 source sets
  `strict_booleans: true`, and serde-saphyr 0.0.6 defaults duplicate keys to an
  error, so the historical v0.8.0 guide matches its implementation. The v0.9.0
  section overstates the behavioural change.
- The localization example in the historical v0.8.0 guide calls the consuming
  `Command::try_get_matches` and then borrows the same `command` in its error
  handler. Use `try_get_matches_mut` so the command remains available.
- The historical `GreetArgs` example combines `default_value = "!"` with
  `cli_default_as_absent`, while the same guide states that `default_value`
  inference is unsupported. Prefer the `default_value_t` form shown later in
  that guide, or supply an explicit `#[ortho_config(default = ...)]`.
- The historical subcommand example derives
  `ortho_config_macros::SelectedSubcommandMerge`, but the guide's installation
  section does not declare `ortho_config_macros`. The v0.8.0 `ortho_config`
  crate re-exports the derive, so the example compiles with
  `ortho_config::SelectedSubcommandMerge`.
- The historical v0.8.0 guide says the crate returns
  `OrthoError::MissingRequiredValues`. That variant is not part of v0.8.0; the
  v0.9.0 migration guide records it as proposed future work, and the v0.12.0
  release introduces it for derived loaders. Read the historical statement as
  forward-looking.
- The imported guides link to upstream `adrs/` documents that this repository
  does not import, including ADR-0029 on Windows path shapes. Read those links
  as references to the upstream repository at the tagged commit; Table 2
  records the resolution.
- The imported user's guide example for application-boundary errors prints the
  failure but returns `()`, so the process exits successfully after rejecting a
  value. An application should return a non-zero status while preserving the
  success path:

  ```rust
  use std::process::ExitCode;

  use ortho_config::{OrthoConfig, OrthoError};
  use serde::Deserialize;

  #[derive(Debug, Deserialize, OrthoConfig)]
  struct Config {
      port: u16,
  }

  fn main() -> ExitCode {
      match Config::load_from_iter(["acme", "--port", "not-a-number"]) {
          Ok(config) => {
              println!("port={}", config.port);
              ExitCode::SUCCESS
          }
          Err(error) => {
              match error.as_ref() {
                  OrthoError::CliParsing(clap_error) => eprintln!("{clap_error}"),
                  other => eprintln!("configuration error: {other}"),
              }
              ExitCode::FAILURE
          }
      }
  }
  ```

- The v0.9.0 migration guide's `LocalizedParse` example ends with the rustdoc
  hidden line `# Ok::<(), clap::Error>(())` inside a plain Markdown fence, so a
  reader who copies the block sees a stray `#` line. The visible body is the
  same code without that line; place it in a function that returns
  `Result<(), clap::Error>`.
- The v0.9.0 guide's dependency example writes an inline `ortho_config` table
  across several lines. TOML 1.0 does not allow newlines inside an inline
  table, so write the entry on one line or use a `[dependencies.ortho_config]`
  table.

## Relative-link mappings

Imported files keep their upstream relative links byte for byte. The table
below records where those links land. Anchors are preserved verbatim, so an
anchor written in an imported file can be appended to the local destination in
this table.

| Link target as written                                               | Local destination or resolution                                                                                                                     |
| -------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `users-guide.md`                                                     | `docs/users-guide.md` navigation note directs readers to `docs/ortho-config-users-guide.md`                                                         |
| `v0-9-0-migration-guide.md`                                          | `docs/v0-9-0-migration-guide.md`                                                                                                                    |
| `v0-10-0-migration-guide.md`                                         | `docs/v0-10-0-migration-guide.md`                                                                                                                   |
| `v0-11-0-migration-guide.md`                                         | `docs/v0-11-0-migration-guide.md`                                                                                                                   |
| `v0-12-0-migration-guide.md`                                         | `docs/v0-12-0-migration-guide.md`                                                                                                                   |
| `../CHANGELOG.md`                                                    | [Upstream CHANGELOG.md][upstream-changelog]                                                                                                         |
| `../README.md`                                                       | [Upstream README.md][upstream-readme]                                                                                                               |
| `../examples/hello_world/`                                           | [Upstream hello_world example][upstream-hello]                                                                                                      |
| `../ortho_l10n/README.md`                                            | [Upstream ortho_l10n README][upstream-l10n]                                                                                                         |
| `adrs/...`                                                           | [Upstream ADR directory][upstream-adrs]                                                                                                             |
| `cargo-orthohelp-api-guide.md` (including `#structured-output-rule`) | Local `docs/cargo-orthohelp-api-guide.md` route to [the upstream API guide][upstream-api] and [its structured-output rule][upstream-api-structured] |
| `cargo-orthohelp-design.md`                                          | Local `docs/cargo-orthohelp-design.md` route to [the upstream design][upstream-design]                                                              |
| `developers-guide.md#development-build-standard`                     | Local route section in `docs/developers-guide.md` to [the upstream section][upstream-build-anchor]                                                  |
| `developers-guide.md#the-manual-requirement-schema-contract`         | Local route section in `docs/developers-guide.md` to [the upstream section][upstream-schema-anchor]                                                 |
| `developers-guide.md`                                                | Local route sections in `docs/developers-guide.md`, which link to the pinned upstream guide                                                         |

_Table 2: Relative-link resolution for imported documents._

Links that already use an absolute URL are unchanged and resolve directly.
makeutil's own `docs/users-guide.md` and `docs/developers-guide.md` are
distinct documents; their imported-link notes and route sections point at the
pinned upstream content rather than presenting local guidance as upstream
material. The navigation note in makeutil's user guide links back to this
record.

[upstream-changelog]: https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/CHANGELOG.md
[upstream-readme]: https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/README.md
[upstream-hello]: https://github.com/leynos/ortho-config/tree/00d273c3bf3fa0b8009195c67be354df907c4a41/examples/hello_world
[upstream-l10n]: https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/ortho_l10n/README.md
[upstream-adrs]: https://github.com/leynos/ortho-config/tree/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/adrs
[upstream-build-anchor]: https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/developers-guide.md#development-build-standard
[upstream-schema-anchor]: https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/developers-guide.md#the-manual-requirement-schema-contract
[upstream-api]: https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/cargo-orthohelp-api-guide.md
[upstream-api-structured]: https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/cargo-orthohelp-api-guide.md#structured-output-rule
[upstream-design]: https://github.com/leynos/ortho-config/blob/00d273c3bf3fa0b8009195c67be354df907c4a41/docs/cargo-orthohelp-design.md
