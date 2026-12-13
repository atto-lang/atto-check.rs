# atto-check.rs

Rust implementation boundary for `atto check`. The existing implementation remains in [atto-cli](https://github.com/atto-lang/atto-cli) until an independently tested extraction is available.

Follow [AttoLang organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md).

## Layout

- `src/`: reusable Rust core scaffold.
- `cli/`: standalone Rust CLI workspace member; only help and version are operational.
- `mcp/`, `agent/`, `web/`, `proto/`, `formal/`: reserved boundaries, not implemented services or proof claims.
- `tests/`: workspace layout regression checks; CLI subprocess tests are in `cli/tests/`.
- `.atto.cli.toml`: current packaging descriptor shape, not release qualification.
- `.atto.mcp.toml`: draft interface inventory, not a canonical installer contract.

Run `cargo test --workspace --locked`. Do not publish, register or replace the existing launcher command until the real implementation has been extracted and qualified.

## CLI contract

Intended command: `atto check FILE [FILE ...]` through the existing launcher; the independent Rust component is an extraction boundary, not a replacement today. The [check verdict contract](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/check-verdict-v1.md) distinguishes accepted (0), recognized source rejection (1), and no verdict (2); missing/unsupported/abnormal compiler evidence must not count as a source rejection or success. A nonempty file batch uses the maximum under Accepted < Rejected < NoVerdict; empty input is invalid. Direct JS/Forge restricted JSONL evidence does not establish full language checking or launcher adapter qualification. Standalone help/version are scaffold-only; other flags must be inventoried from actual implementations.

### Specification and qualification

Candidate v1 sources: [commands](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [manifest/distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md), [Rust repository layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). These are contract requirements, not release evidence. A CLI component owns its parser; generic launcher forwarding preserves native arguments and structured stdout. Managed installation requires a reviewed exact-version catalog, verified artifacts and qualified direct/launcher operation tests; layout/help alone is not qualification. Record unsupported and not-executed cases explicitly.

### Detailed arguments and options

The companion [command reference PR #2](https://github.com/atto-lang/atto-check.rs/pull/2) adds `docs/CLI_REFERENCE.md` with repository-local source/README evidence and outstanding qualification gaps. That document is a separate candidate, not an installed interface. Use it alongside the [central recovered command reference PR #6](https://github.com/atto-lang/atto-cli-spec.md/pull/6). Once both documentation changes are integrated, keep the local reference and central registry synchronized; do not duplicate or independently redefine flag semantics.


<!-- atto-cli-bootstrap:begin -->

## AttoLang CLI component

AttoLang source and type-checking CLI.

### Responsibilities

Syntax, type, ownership, effects and semantic diagnostics.

### Command-line interface

Target launcher interface:

```bash
atto check --help
```

Command availability depends on implementation,
launcher registration and release qualification.

### Architecture requirements

- All user-facing executables must be written in Rust.
- Use flags-2-env for command-line argument parsing.
- Maintain a versioned .cli-flags.toml.
- Use atto-cli-core.rs for shared CLI infrastructure.
- Support independent installation and versioning.
- Support delegation from the canonical atto launcher.
- Preserve argument ordering, boundaries and exit codes.
- Do not require Python for CLI execution.
- Preserve explicit error handling.
- Reject unsupported operations instead of silently succeeding.

### Installation and distribution

Qualified components should support:

- Atto managed component catalogs.
- Versioned HTTPS release archives.
- Homebrew, where an approved package exists.
- Local Rust source builds.

Installation instructions must distinguish available
release channels from planned distribution methods.

### Testing and conformance

Maintain appropriate:

- Rust unit tests.
- Integration tests.
- CLI argument parsing tests.
- Positive and negative acceptance tests.
- Property-based tests.
- Direct executable conformance tests.
- Launcher-mediated conformance tests.
- Cross-backend equivalence tests.
- Formal models and verification where applicable.

Tests must distinguish:

- PASSED
- FAILED
- UNSUPPORTED
- NOT_EXECUTED
- INCONCLUSIVE

A source-only check, skipped test or zero-step CI
workflow does not establish executable conformance.

### Repository metadata

| Property | Desired value |
| --- | --- |
| Repository | atto-lang/atto-check.rs |
| Language | Rust |
| Category | compiler |
| Homepage | https://atto-lang.github.io |
| Topics | atto-lang, rust, cli, developer-tools, compiler |

### Related repositories

- [AttoLang](https://github.com/atto-lang)
- [atto-cli](https://github.com/atto-lang/atto-cli)
- [atto-cli-core.rs](https://github.com/atto-lang/atto-cli-core.rs)
- [atto-spec](https://github.com/atto-lang/atto-spec)
- [atto-cli-spec.md](https://github.com/atto-lang/atto-cli-spec.md)
- [atto-cli-conformance](https://github.com/atto-lang/atto-cli-conformance)
- [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance)
- [atto-tooling-conformance](https://github.com/atto-lang/atto-tooling-conformance)
- [atto-formal-verification](https://github.com/atto-lang/atto-formal-verification)
- [flags-2-env](https://github.com/flags-2-env/flags-2-env)

### Implementation status

Consult the repository implementation, exact-commit
test evidence and qualified release catalog.

This documentation does not independently establish
feature availability or backend parity.

<!-- atto-cli-bootstrap:end -->
