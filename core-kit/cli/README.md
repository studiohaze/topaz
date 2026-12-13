# Core Kit commands

The command implementation lives in `src/`. Topaz handles options, project
configuration, compiler requests, diagnostics, filesystem grants, verification,
Cargo builds, source maintenance, release archives and local installation. The native adapter
supplies the operating-system and callable connections those commands use.

The exported `run` function takes six arguments, in this order.

| Argument | Purpose |
| --- | --- |
| `args` | The original command arguments |
| `repositoryRoot` | The selected Core Kit data checkout |
| `compile` | Call the canonical compiler with request JSON and a Topaz source-provider closure |
| `process` | Run an executable with an argument array, working directory and environment, inheriting its streams |
| `native` | Inspect paths and file metadata, create and move directories, copy files, apply admitted file modes and report the Kit's build target |
| `capture` | Run a metadata command and return its exit code, stdout and stderr |

The compiler runs with a capability-free host. Its source-provider callback
returns to the original CLI context, where Topaz supplies requested project
facts. Rust transports values across that boundary and does not parse a
project manifest or discover its module graph. The CLI uses the public runtime
and the canonical compiler provided in the checkout.

## Commands

The examples below use `topaz-core-kit` as the executable name. Use the
repository launcher or the path of your locally built executable as needed.

```text
topaz-core-kit help
topaz-core-kit --version
topaz-core-kit kit binary-info --file out/core-kit-bootstrap/topaz-core-kit
topaz-core-kit check --root examples/core-kit/project
topaz-core-kit emit-rust --root examples/core-kit/project --out out/project.rs
topaz-core-kit request --root examples/core-kit/project --out out/project.request.json
topaz-core-kit build --root examples/core-kit/project --out-dir out/project-native
topaz-core-kit check --source examples/core-kit/hello.tpz
topaz-core-kit emit-rust --source examples/core-kit/hello.tpz --out out/hello.rs
topaz-core-kit request --source examples/core-kit/hello.tpz --out out/hello.request.json
topaz-core-kit check --request out/project.request.json
topaz-core-kit build --request out/project.request.json --out-dir out/replayed-project
topaz-core-kit kit build
topaz-core-kit kit build --out-dir out/my-kit
topaz-core-kit kit refresh --check
topaz-core-kit kit refresh
topaz-core-kit kit payload-assemble --build-dir <build-directory> --recipe <repository-relative-recipe> --out-dir <new-candidate-directory>
topaz-core-kit kit payload-pack --payload-dir <candidate> --out-dir <new-release> --repository studiohaze/topaz --tag <release-tag> --source-commit <40-character-commit>
topaz-core-kit kit install --archive <matching-archive>
topaz-core-kit kit install --check
```

`check`, `emit-rust` and `build` require exactly one of `--root`, `--source`
and `--request`. The `request` command creates a snapshot from either `--root`
or `--source`. Emission and request commands require `--out`, while native
program builds require `--out-dir`.

Paths are relative to the caller's working directory. Emission and request
commands create missing parent directories after their input is admitted and
any required compilation succeeds. Native program and Kit builds create their
output directory and accept an empty directory or one marked by the same kind
of earlier build. They refuse to overwrite an unrelated project or use an
output containing symlink entries.

Supply `--recipe` relative to the checkout root, including the
`core-kit/distribution/` directory.
The CLI accepts either slash separator and records forward slashes. Payload
assembly and packaging require a new `--out-dir`. The catalogue
selects the installed version's location inside the checkout.

Compiler diagnostics include their code, module index and byte range. A
rejected compile returns a failure and is not written as generated Rust or
passed to Cargo. The native boundary prints returned errors on stderr.

## Project and source inputs

`--root` reads `topaz.toml` for one package and resolves local module imports
through the canonical compiler's existing fact-provider interface. The Topaz
provider supplies source text, directory entries and physical containment
information as the compiler requests them. It does not parse import syntax.
The bundled project uses two source modules and needs no additional download.

The supported package dependency is the bundled `std` version. Other package
dependencies, extern replay and private evaluator requests are outside this
project contract and return an explicit error. The
[project guide](../PROJECTS.md) documents the manifest, source limits,
containment rules and filesystem grants.

`--source` creates a complete virtual one-file request with the bundled
`std.bytes`, `std.fs`, `std.io`, `std.json` and `std.toml` boundary modules.
It does not read a project manifest. Use `--root` for local imports or supply
a complete saved request. Source text and the bundled standard-module text
together are limited to 16 MiB in source mode.

`--request` accepts two saved input formats.

| Format | Contents and behavior |
| --- | --- |
| `topaz.compiler.stage1-exchange/v2` | A complete public compiler request with source facts and standard modules |
| `topaz.core-kit.project-request/v1` | A public compiler request together with the project configuration and filesystem grants |

Both paths enforce the canonical source-set identity and resource budgets and
reject duplicate facts or modules, incomplete entry facts and extern replay.
The command selects `typed` for checking and `rust-source` for emission or
native builds. Saved inputs do not read missing facts from the ambient
filesystem.

`request --root` asks the compiler to discover and check the module graph, then
saves the collected facts in deterministic order with the project configuration.
It records logical paths rather than the project's absolute location. The
original project directory is not required for replay. Preserve this project
envelope when native rebuilds need the same filesystem grants. A raw Stage 1
request carries no project grant configuration.

## Native program builds

`src/native_build.tpz` writes the generated Rust, native entry template,
capability configuration, Cargo manifest and fixed public runtime lockfile
into the selected output directory. It calls Cargo through the process
callback with an explicit argument array, working directory and environment.

The shared Topaz toolchain policy verifies installed Rust/Cargo 1.96.0 and
checks that Rust's host matches the Kit's native target. It sets
`RUSTUP_AUTO_INSTALL=0`, Cargo offline mode and `--frozen`, then selects the
explicit target. The toolchain and platform linker or SDK must already exist.
A successful command reports the complete native executable path and does
not run the program automatically.

Project builds generate a host using `NativeHost::with_fs_capabilities`.
Read and write roots remain separate. An omitted grant is an empty grant,
including a project with no filesystem declaration. Grant paths are relative
to the application's working directory when launched, so the binary does not
embed the build machine's absolute project path. The saved project envelope
retains those grants for later builds.

Standalone `--source` builds and raw Stage 1 requests use ordinary process
filesystem access. Their native adapter uses the public runtime stack contract
and propagates the generated main function's exit code or error.

## Rebuild the Kit

`kit build` is implemented in Topaz. It reads current CLI files through
`REQUEST.json`, prepares the closed CLI input, invokes the canonical compile
callback and links the resulting Rust into a new Kit. It does not invoke a
bootstrap shell script or regenerate the compiler core.

The default output is `out/core-kit-build` under the selected checkout. An
explicit `--out-dir` is relative to the caller. The command retains
`cli.request.json`, `cli.response.json` and `generated_cli.rs` alongside the
new executable, and reuses the checkout's `compiler/target` cache.

Before compiling, `kit build` reads the generated core from its canonical location and validates the CLI source and directory mappings. It deliberately
reads current mapped source bytes so a local edit can be built. Keep the
committed initial snapshot and source mappings current before
publishing the source change.

The Topaz toolchain policy chooses the version, host target, Cargo arguments
and environment. The native adapter captures tool metadata, creates the
selected output directory and copies the resulting executable while retaining
its permissions. A local Kit build does not replace or activate an installed
release. Invoke its reported executable path. See [BUILD.md](../BUILD.md) for
the separate source bootstrap that starts
without running a prebuilt Kit.

## Release commands

`kit binary-info --file FILE` reports a native executable's format, target,
sections and imported libraries. `kit payload-assemble` takes the completed
output of `kit build` and the platform recipe. `kit payload-pack` produces the
release archive and its catalogue row on the target host. See the
[release guide](../PAYLOADS.md) for the full command sequence.

`kit install --archive ARCHIVE` installs the archive selected by this
checkout. `kit install --check` reports the selected installation. The root
installers handle downloads and initial startup. See the
[download guide](../../dist/README.md).

Use `kit refresh` after editing the CLI source layout. See the
[maintenance guide](../MAINTENANCE.md) for source mappings and backups.
