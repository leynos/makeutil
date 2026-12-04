# Documentation contents

[Documentation contents](contents.md) is the index for makeutil's documentation
set.

## Project guides

- [User guide](users-guide.md) explains how to use the generated project and
  its public build and test commands.
- [Developer guide](developers-guide.md) explains the local workflow and
  implementation tooling for contributors.
- [Repository layout](repository-layout.md) explains the generated project's
  top-level files, directories, and ownership boundaries.
- [Version 0.1.0 migration guide](v0-1-0-migration-guide.md) explains how to
  replace the removed greeting API with the parse command and JSON contract.
- [Version 0.1.1 migration guide](v0-1-1-migration-guide.md) explains the
  `unexport` directive facts and why consumers must now read `exported`.
- [Version 0.1.2 migration guide](v0-1-2-migration-guide.md) explains how bare
  expansion lines are reported and why diagnostic locations moved.
- [Polonius migration](polonius.md) records the compiler requirement,
  borrow-centric design rules, and audit inventory.
- [Documentation style guide](documentation-style-guide.md) defines the
  spelling, structure, Markdown, Architecture Decision Record (ADR), Request
  for Comments (RFC), and roadmap conventions used by this documentation set.

## Architecture and design

- [Terms of reference](terms-of-reference.md) defines the problem space,
  stakeholders, scope, constraints, and success criteria for `makeutil`.
- [Technical design](design.md) describes the command contract, data model,
  architecture, security boundaries, and verification strategy.
- [ADR-0001: Parse one GNU Makefile into versioned JSON facts](adrs/adr-0001-single-file-gnu-make-parse.md)
  records the first-slice boundary, accepted on 2026-07-13.
- [ADR-0002: Represent bare `export` and `unexport` directives as valueless
  variable facts][adr-0002] records the schema-preserving representation,
  accepted on 2026-08-13 and amended for `unexport` on 2026-09-25.
- [ADR-0003: Report bare expansion lines by what GNU Make can make of
  them][adr-0003] records which expansion lines keep a report `complete`,
  accepted on 2026-09-28.
- [Execution plans](execplans/) describe approved, milestone-oriented delivery
  work:
  - [Implement ADR-0001](execplans/adr-0001-single-file-gnu-make-parse.md)
    plans the single-file GNU Make parser and its verification.
  - [Parse bare export directives](execplans/bare-export-directives.md) plans
    the removal of the fatal abort on `export` and `unexport` directives.
  - [Migrate OrthoConfig to v0.12.0](execplans/issue-137-migrate-from-ortho-config-v0-8-0-to-v0-12-0.md)
    plans the dependency upgrade, release-documentation import, and regression
    coverage.

## Rust reference material

- [Reliable testing in Rust via dependency injection](reliable-testing-in-rust-via-dependency-injection.md)
  explains how to keep tests deterministic by injecting environment, clock,
  filesystem, and other external dependencies.
- [Rust doctest Don't Repeat Yourself guide](rust-doctest-dry-guide.md)
  explains how to write maintainable, executable Rust documentation examples.
- [Rust testing with `rstest` fixtures](rust-testing-with-rstest-fixtures.md)
  explains fixture-based, parameterized, and asynchronous testing with `rstest`.
- [`rstest-bdd` user's guide](rstest-bdd-users-guide.md) explains how to write
  and run Behaviour-Driven Development scenarios, step definitions, and
  fixtures with `rstest-bdd`.
- OrthoConfig reference material:
  - [OrthoConfig user's guide](ortho-config-users-guide.md) documents the
    configuration and command-line derivation library used by the CLI adapter,
    imported from OrthoConfig v0.12.0.
  - [v0.9.0 migration guide](v0-9-0-migration-guide.md),
    [v0.10.0 migration guide](v0-10-0-migration-guide.md),
    [v0.11.0 migration guide](v0-11-0-migration-guide.md), and
    [v0.12.0 migration guide](v0-12-0-migration-guide.md) record
    the upstream changes reviewed for the upgrade.
  - [Migration applicability](ortho-config-migration-applicability.md) records
    which upstream migration sections apply to `makeutil` and why.
  - [Imported documentation provenance](ortho-config-provenance.md) records the
    source commit, verified digests, retained history, and relative-link
    mappings for the imported guides.
  - [cargo-orthohelp API guide route](cargo-orthohelp-api-guide.md) and
    [design guide route](cargo-orthohelp-design.md) send imported links to the
    pinned upstream documents.
  - [Historical v0.8.0 user's guide](ortho-config-v0-8-0-users-guide.md)
    preserves the guide imported for the previous dependency era.

## Engineering practice

- [Complexity antipatterns and refactoring strategies](complexity-antipatterns-and-refactoring-strategies.md)
  explains cognitive complexity, the bumpy-road antipattern, and refactoring
  approaches for maintainable code.
- [Scripting standards](scripting-standards.md) explains the preferred Python
  scripting stack, command execution patterns, and test expectations for helper
  scripts.

[adr-0002]: adrs/adr-0002-bare-export-directive-representation.md
[adr-0003]: adrs/adr-0003-bare-expansion-lines.md
