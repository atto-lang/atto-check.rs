# Check CLI reference

## Current executable ownership

Use `atto check FILE...` in [atto-cli](https://github.com/atto-lang/atto-cli), not the independent scaffold. The standalone `atto-check` currently accepts only `-h/--help` or `--version` as a single argument; all operations exit 2 (unavailable). Source: `cli/src/main.rs`, blob 871d5d0c72db16022a4d6ed43c4e048db79faf5f.

The launcher accepts at least one file, `--format human|json|jsonl` (human default), `--compiler PROGRAM`, repeatable `--compiler-arg ARG`, one of `--release`, `--strict-aot`, `--hard-rt`, and orthogonal `--freestanding`. Permissions: `--permission-check=runtime|compile` (runtime default), `--allow-all`, `--no-prompt`, scoped `--allow-<category>[=SCOPE]` and `--deny-<category>[=SCOPE]` for read, write, net, env, run, sys, ffi, import. Use equals for comma-separated scopes; bare means entire category. Backend support is separate.

Exit 0 accepted, 1 recognized rejection, 2 no verdict; see [check verdict specification](https://github.com/atto-lang/atto-cli-spec.md/blob/main/spec/check-verdict-v1.md). Opt-in structured backend diagnostic profile [launcher #65](https://github.com/atto-lang/atto-cli/pull/65) is a candidate, not main support. Standalone extraction must preserve these arguments, outputs, and meaningful positive/negative tests before registration.

Central recovery: [atto-cli-spec.md #6](https://github.com/atto-lang/atto-cli-spec.md/pull/6). Source inspection only; binaries and CI not executed in this pass. Do not infer release qualification or backend parity.
