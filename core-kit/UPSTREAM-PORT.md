# Public upstream port record

The runtime and seed implementation here accompanies Topaz 5.21.2.

The development source is not public. Its existence is not a public license
grant for all of its contents. This port uses the selected public seed scope
recorded in [compiler/seed/runtime.json](../compiler/seed/runtime.json), and
the seed runner from the same source state.

## Ported paths

- `compiler/Cargo.toml`
- `compiler/rust-toolchain.toml`
- `compiler/generated/native/compiler.rs`
- `compiler/generated/native/compiler.json`
- `compiler/crates/topaz_diag/**`
- `compiler/crates/topaz_syntax/**`
- `compiler/crates/topaz_value/**`
- `compiler/crates/topaz_product_runtime/**`
- `compiler/crates/topaz_rt/**`
- `compiler/crates/topaz_host_none/**`
- `compiler/crates/topaz_host_native/**`
- `compiler/crates/topaz_seed_compiler/**`
- `compiler/crates/topaz_seed/**`

The six seed runtime crates are the approved public runtime closure. The
native host adapter is ported separately because it is the OS boundary needed
by native programs, not part of the no-capability seed compiler. Studio Haze
Inc. licensed `topaz_host_native` under Apache-2.0 on 2026-10-31, as recorded
in [the Core Kit notice scope](distribution/NOTICE-SCOPE.md).

## Deliberately not ported

The full `topaz_cli` workspace, Rust reference compiler, Lispex evaluator,
MCP services, private product assets, and generated program images are not
inputs to this Core Kit path. Their omission is intentional and keeps command
policy in Topaz rather than importing the website product.

The canonical Topaz source under
`compiler/crates/topaz_self_frontend/topaz/` was already present in this
repository and matches the source files named by
`compiler/generated/native/compiler.json`.

The canonical core request is in `compiler/seed/initial`. The CLI uses its
own source mappings and request under `core-kit/cli`. See the
[release observations](VALIDATION.md) for native builds by version.

The new Core Kit adapter, generator and Topaz commands are local additions,
not an import of the private full CLI. No new assertion about the entire
development repository's licensing is made here.
