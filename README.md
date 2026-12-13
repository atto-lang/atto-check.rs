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
