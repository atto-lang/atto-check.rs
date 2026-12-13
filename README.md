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
