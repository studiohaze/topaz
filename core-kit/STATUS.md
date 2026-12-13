# Core Kit implementation status

Core Kit 0.2.0 uses the canonical Topaz 5.21.3 compiler and public runtime.
The source build produces a native CLI from the checked-in Topaz modules.
The host supplies Rust/Cargo 1.96.0 and a native linker.

A packaged release uses one native build for each supported target. The
catalogue lists the published archives available for this checkout. See
[BUILD.md](BUILD.md) for source builds, [PAYLOADS.md](PAYLOADS.md) for release
packaging and the [download guide](../dist/README.md) for installation.
