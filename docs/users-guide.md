# User guide

This guide explains how to parse one GNU Makefile into source-faithful JSON
facts with `makeutil`.

> **Arriving from imported OrthoConfig documentation?** OrthoConfig's imported
> guides keep the upstream relative link `users-guide.md`, which lands here.
> The guide they mean is
> [the OrthoConfig user's guide](ortho-config-users-guide.md). Keep any link
> fragment: for example, `#switch-between-named-profiles` becomes
> `ortho-config-users-guide.md#switch-between-named-profiles`. The
> [provenance record](ortho-config-provenance.md) maps every other
> upstream-relative link.

Integrations upgrading from the greeting scaffold should follow the
[version 0.1.0 migration guide](v0-1-0-migration-guide.md). Integrations
upgrading from 0.1.0 should read the
[version 0.1.1 migration guide](v0-1-1-migration-guide.md).

## Install a prebuilt binary

Each release publishes statically linked Linux binaries for two targets,
`x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`. Each binary is
named `makeutil-<target>` and sits beside a `makeutil-<target>.sha256` checksum
file. Download both from the release, then verify the binary before installing
it:

```shell
case "$(uname -m)" in
  x86_64) target=x86_64-unknown-linux-musl ;;
  aarch64) target=aarch64-unknown-linux-musl ;;
  *) echo "Unsupported architecture" >&2; exit 1 ;;
esac
sha256sum --check "makeutil-${target}.sha256"
mkdir -p ~/.local/bin
install -m 0755 "makeutil-${target}" ~/.local/bin/makeutil
```

cargo-binstall reads the same release assets from the crate metadata. On a
glibc host it maps the `-gnu` target to the `-musl` binary for the same
architecture.

On any other platform, build from source with the pinned nightly toolchain.

## Parse a file

Pass exactly one UTF-8 path to the `parse` subcommand:

```shell
makeutil parse Makefile
```

The command writes one compact JSON document followed by a newline. It reports
explicit rules, recipes, variable definitions, include directives, conditional
ancestry, source locations, and parser diagnostics. It does not evaluate Make
expressions, run recipes or shell functions, or open reported include paths.

## Parse standard input

Use `-` for standard input and supply the logical path recorded in the report:

```shell
makeutil parse --stdin-filename Makefile - < Makefile
```

`--stdin-filename` is required with `-` and rejected for file paths. These
arguments are command-line-only: environment variables and configuration files
cannot supply them.

Path and standard-input sources may contain at most 16 MiB (16,777,216 bytes).
The limit is inclusive. A larger source fails before parsing with exit code 2,
writes a `makeutil: source-too-large: DETAIL` diagnostic to standard error, and
emits no JSON.

## Interpret results

The normative output contract is
[`schemas/makeutil.parse.v1.schema.json`](../schemas/makeutil.parse.v1.schema.json).
Byte ranges are zero-based and end-exclusive. Display lines and byte columns
are one-based.

| Exit code | Meaning                                                                |
| --------- | ---------------------------------------------------------------------- |
| `0`       | Parsing completed and JSON was emitted.                                |
| `1`       | Parsing recovered partial facts with diagnostics and JSON was emitted. |
| `2`       | Invocation, input, UTF-8, internal, serialization, or output failed.   |

_Table 1: `makeutil parse` exit codes._

Fatal failures write a stable `makeutil: OPERATION: DETAIL` diagnostic to
standard error and do not intentionally emit JSON. Control characters in
caller-supplied paths are escaped in this diagnostic, so its first line cannot
be forged. The JSON report preserves the exact caller-supplied logical path.
Recovered reports are insufficient proof that a Makefile is compliant.

### Bare `export` directives

A bare `export NAME` directive names a variable without assigning a value on
that line. Such a directive appears in the `variables` array with `operator`
set to the empty string, `raw_value` set to the empty string, `exported` set to
`true`, and `define_block` set to `false`. A consumer that wants only genuine
assignments should therefore filter on a non-empty `operator`; the predicate
`operator == "" && define_block == false` identifies a directive, either
`export` or `unexport`, rather than an assignment, and `exported` tells the two
apart. A name may appear twice, once for its assignment and once for the
directive that exports it, so the operator rather than the name distinguishes
the two.

A directive naming several variables, such as `export A B C`, yields one entry
per name and reports `complete`. The names may be spread across a line
continuation.

The empty operator is shared with `define` blocks, which is why `define_block`
is part of the predicate. An `export NAME := value` line is an ordinary
assignment: it reports its real operator and its value, with `exported` set to
`true`.

A bare `export` with no names at all means "export every variable", which
schema version 1 cannot express. Such a line produces no entry rather than an
invented one, a diagnostic explains the omission, and the report is
`recovered`. The same holds for `export define NAME`, and for a line exporting
a variable whose name is itself `export`, `override` or `define`, none of which
the parser names.

`override export NAME` is reported as an ordinary export directive, although
GNU Make itself rejects that combination. Its multi-name form is `recovered`.

A directive whose exported names include `export`, `override` or `define`, such
as `export export FOO`, retains every nameable fact and reports `recovered`
with a diagnostic. This prevents the report from claiming `complete` while
omitting a name the parser cannot represent.

### `unexport` directives

An `unexport NAME` directive keeps a variable out of the environment of recipe
commands. It is reported exactly as a bare `export NAME` is, except that
`exported` is `false`: an entry in `variables` with `operator` and `raw_value`
set to the empty string and `define_block` set to `false`. A directive naming
several variables yields one entry per name, and the report is `complete`,
except where a name is `export`, `override` or `define`: as for `export`,
`unexport override FOO` keeps `FOO` but cannot represent `override` as a name,
so the report is `recovered` with a diagnostic.

The predicate `operator == "" && define_block == false` therefore identifies a
directive of either kind. Read `exported` to tell them apart: `true` for
`export NAME` and `false` for `unexport NAME`. Before `unexport` was supported,
every directive entry had `exported` set to `true`, so a consumer that treated
the predicate alone as "this name is exported" must now read `exported` as well.

`unexport NAME = value` is an ordinary assignment with its real operator and
value and `exported` set to `false`. A bare `unexport` with no names reverses a
bare `export`, which schema version 1 cannot express, so like a bare `export`
it yields no entry, a diagnostic, and a `recovered` report. `unexport` is a
directive only at the start of a line: `export unexport` exports a variable
called `unexport`.

When `export` and `unexport` both prefix a line, the rule depends on whether
the line is a directive or an assignment. On a directive, the leading
`unexport` decides: `unexport export FOO` yields a directive entry for `FOO`
with `exported` set to `false`. On an assignment, `export` is a modifier
wherever it appears, as GNU Make treats it: `unexport export FOO = 3` is an
assignment of `3` to `FOO` with `exported` set to `true`.

### Bare expansion lines

A line holding nothing but a function call or variable expansion, such as
`$(info ...)` or `$(eval ...)`, is expanded by GNU Make and its result parsed.
`makeutil` cannot expand, so it reports these lines by what they can define:

- `$(info ...)`, `$(warning ...)` and `$(error ...)` expand to empty text. A
  line of those calls, with or without a trailing comment, adds nothing to the
  report. A read-time guard such as `$(error VERSION must be set)` inside an
  `ifeq` or `ifneq` block leaves the report `complete`. Make expands the
  arguments first, so a nested `$(eval ...)` or `$(call ...)`, as in
  `$(info $(eval X := 1))`, makes the line an expansion that may define
  something, and the report is `recovered`.
- Any other expansion line, such as `$(eval ...)`, `$(call ...)`,
  `$(foreach ...)` or a bare `$(VAR)`, may define a rule or a variable the
  report cannot show. It adds the diagnostic
  `expansion line may define rules or variables a static parse cannot see`,
  located on that line, and the report is `recovered`.

A line starting with an expansion that also has a colon or an assignment
operator outside its references, such as `$(OUT): input` or `$(NAME) = value`,
is still read as a rule or an assignment. See
[ADR-0003](adrs/adr-0003-bare-expansion-lines.md) for the reasoning.
