# Core Kit implementation

Core Kit combines the canonical Topaz compiler, a CLI written in Topaz and the
public native runtime. This directory contains the command implementation,
its initial compile inputs, native connection code and developer workflows.
The [root README](../README.md) introduces the product and its distribution.

## Implementation boundaries

| Location | Responsibility |
| --- | --- |
| [`cli/src/`](cli/src) | Commands, projects, compiler requests, diagnostics, builds, maintenance and payload policy in Topaz |
| [`cli/initial/request.json`](cli/initial/request.json) | Complete initial input for compiling the CLI |
| [`cli/REQUEST.json`](cli/REQUEST.json) | Explicit source and standard-module mappings |
| [`cli/templates/`](cli/templates) | Native program entry, default capabilities and public runtime lockfile |
| [`native/src/lib.rs`](native/src/lib.rs) | Canonical compiler callback and source-provider relay |
| [`native/src/process.rs`](native/src/process.rs) | Child processes, terminal I/O and bounded output capture |
| [`native/src/platform.rs`](native/src/platform.rs) | Rooted path inspection, directory and file operations, file modes and target metadata |
| [`native/src/main.rs`](native/src/main.rs) | Native entry point and exit or error handling |
| [`native/src/bin/generate-cli.rs`](native/src/bin/generate-cli.rs) | Mechanical initial-input materialization for a source bootstrap |
| [`../compiler/core-kit-native/Cargo.toml`](../compiler/core-kit-native/Cargo.toml) | Native package manifest inside the public Cargo workspace |
| [`distribution/`](distribution) | Versioned platform recipes, component records, notices and runtime companions |
| [`downloads.data`](downloads.data) | Pinned GitHub Release archive names, sizes and SHA-256 |
| [`../install-core-kit`](../install-core-kit) and [`../install-core-kit.cmd`](../install-core-kit.cmd) | First-run OS adapters that verify the archive before starting its installer |

The CLI export takes `args`, `repositoryRoot`, `compile`, `process`, `native`
and `capture`. The canonical compile callback accepts a JSON request and a
Topaz source provider. The core runs with no ambient filesystem capabilities,
while provider calls return to the original CLI context.

Topaz reads `topaz.toml`, answers the compiler's source queries, chooses native
build arguments and checks the installed toolchain. Rust performs the actual
OS operations and callable transport through the public runtime and canonical
compiler interfaces. Project resolution and command policy live in the Topaz
modules.

## Command paths

The [command guide](cli/README.md) covers source checks, Rust emission, source
and project snapshots, native program builds, Kit builds, source maintenance,
native image inspection, payload assembly and release packaging, and local
installation of a pinned archive.

Project mode supports one package, its local module graph and the bundled
standard modules. A saved project envelope also retains filesystem grants.
See [PROJECTS.md](PROJECTS.md) for the package contract, admitted manifest and
path rules.

Use `kit build` when a Core Kit executable is already available and you want
to compile the current CLI sources. It performs the compile and Cargo-link
sequence in Topaz and writes a local Kit under `out/core-kit-build`.

Use `kit refresh --check` to inspect the current CLI and its recorded inputs
without writing files. Use `kit refresh` after a source-set change to update
the source mappings and initial snapshot together. The command checks
the native callable contract and retains backups before replacing metadata.

Use the repository's `bootstrap` or `bootstrap.cmd` when starting from
Rust/Cargo without running a prebuilt Kit. This path builds the public core
and mechanical generator before compiling and linking the CLI. Both paths
reuse `compiler/target`, preserve request and response files, and leave the
expensive canonical self-regeneration separate.

## Optional platform downloads

Use `install-core-kit` or `install-core-kit.cmd` to download the archive
selected for this checkout and target. The first-run adapter authenticates
the archive against `downloads.data` before starting its installer. The Kit
installs into a temporary directory and activates the completed installation
with a rename. `topaz` and `topaz.cmd` use the selected tag offline.

See the [download guide](../dist/README.md) for platform requirements and the
[release guide](PAYLOADS.md) for assembling and packaging archives.
