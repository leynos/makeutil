# Polonius migration

This project adopts the location-sensitive Polonius borrow-checking analysis
that is the default on the repository's pinned nightly compiler
(nightly-2026-08-06 and later), so no flag selects it. The pin lives in
`rust-toolchain.toml`.

Commands that set `RUSTFLAGS` replace Cargo's configured flags, so each states
the flags it needs. `make test`, `make typecheck` and Whitaker add
`-D warnings` and the build-standard flags; `make build` and `make lint` add
only the build-standard flags, and `make lint` denies warnings through Clippy's
own arguments and `RUSTDOCFLAGS`. Coverage states `-D warnings` and the `lld`
link flag. `make release` keeps the caller's `RUSTFLAGS` and adds nothing,
while the release workflow sets `RUSTFLAGS` to an empty value so the static
musl binary links with the runner's default linker. Use plain `cargo` commands
from this repository so the pinned toolchain is selected; an unpinned
`cargo +nightly` may not include the Cranelift component the pinned toolchain
carries.

## Design rules

- Prefer a single-lookup get-or-create function that returns `&mut V` and
  clones an owned key only on a miss.
- Return references from internal lookup and traversal APIs. Keep ids when
  they are persisted, serialized, compared as identity, or cross a thread or
  process boundary.
- Mutate values in place instead of cloning, modifying, and writing them back.
- Build error context lazily in the failure branch.
- Keep owned values where simultaneous aliasing, suspension points, thread or
  process boundaries, or struct-field lifetimes require them. Polonius changes
  loan liveness, not Rust's aliasing rules.
- Keep loop restructures needed for loop-carried conditional reborrows; the
  current Polonius analysis does not accept full flow-sensitive forms.

Borrow-sensitive sites use one of these greppable comments:

- `POLONIUS(case-3)`, `POLONIUS(lending-iter)`, or
  `POLONIUS(scan-mutate)` marks code that intentionally requires Polonius.
- `POLONIUS-CANDIDATE(...)` marks a deferred rewrite.
- `POLONIUS-REFUSED(...)` records a permanent ownership constraint such as
  aliasing, a suspension point, identity data, or flow sensitivity.

## Audit inventory

The initial audit used nightly `1.98.0-nightly (57d06900f 2026-05-27)` on
13 July 2026. `cargo check` passed with the `-Zpolonius=next` flag that
nightlies of that date still required. The repository contained no
borrow-checker workarounds or owned-value API pressure to rewrite.

### Rewritten sites

| File | Pattern                     | Verified   | Nightly        |
| ---- | --------------------------- | ---------- | -------------- |
| None | No rewrite candidates found | 2026-07-13 | 1.98.0-nightly |

### API evolution targets

| Owning API | Target signature                | Shape          | Status  |
| ---------- | ------------------------------- | -------------- | ------- |
| None       | No lookup or traversal APIs yet | Not applicable | Audited |

### Candidates awaiting stabilization

| File | Candidate           | Status  |
| ---- | ------------------- | ------- |
| None | No candidates found | Audited |

### Refused rewrites

| File | Constraint           | Rationale |
| ---- | -------------------- | --------- |
| None | No refusals recorded | Audited   |
