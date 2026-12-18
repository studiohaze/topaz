# Topaz

Topaz is a general-purpose programming language with typesetting built in. Code that does the same job looks the same no matter who writes it.

[Website](https://topaz.ooo) · [Vision](https://topaz.ooo/en/vision) · [Roadmap](https://topaz.ooo/en/roadmap) · [Download 5.21.3](https://topaz.ooo/en/download) · [Built with Topaz](https://topaz.ooo/en/built-with-topaz) · [Licenses](https://topaz.ooo/en/license)

## Two release lines

| Version | Status | What it is |
| --- | --- | --- |
| 5.21.3 | **Stable** | The release you can install and use today. This repository holds its Core Kit source. |
| 6.0 | **Spec-first redesign** | A new compiler engine and a language that its specification defines first. |

## Where 6.0 is going

Topaz 6.0 starts from the specification. Before the stable release ships, every rule in the new language reference must have an example that passes on the release compiler. The [6.0 reference](https://topaz.ooo/v6.0/en) distinguishes specified behavior, recorded observations and known limitations.

The 6.0 development engine uses checked, typed program data to prepare native code. Its optimization goals include type-specific Rust layouts and direct function calls where the language rules permit them. [ZOCLE](https://topaz.ooo/en/roadmap#zocle) sets out the longer-term direction. The stable release requires independent builds of the official base executable from public source, with matching canonical bytes before signing. The migration tool previews automatic edits and identifies changes that need manual work.

## ATLAS as a release criterion

ATLAS is the flagship program of STUDIO HAZE. The goal is to implement the product throughout in Topaz 6.0. ATLAS is a release criterion for the new compiler.

The release conditions on the [roadmap](https://topaz.ooo/en/roadmap) include these three. The Topaz code for ATLAS must build with the Topaz 6.0 self-compiler. From the same manuscripts, that build must produce the same pages as the existing commercial build, and the self-compiler must compile ATLAS fast enough for everyday development. Benchmark results for Topaz 6.0, measured alongside TypeScript, Python and Rust under the same conditions, must be published. The [roadmap progress records](https://topaz.ooo/en/roadmap#v6-0-0-progress) show recorded verification results. A goal is not a result until its check has been recorded.

## A note from Matt

Hi, I'm Matt Park, the creator of Topaz.

Until now, we've put self-hosting and stability first. The public 5.21 compiler core is written in Topaz. Its generated Rust can be regenerated from the public seed and compared byte for byte. Rebuilding the complete distributed CLI independently is a separate goal. Improving the compiler's own speed and the performance of the programs it generates takes structural changes. That is what 6.0 is for.

Typesetting demands determinism. The same manuscript, fonts, settings and supported execution conditions should produce the same pages, down to the last line break. Any field that needs results it can reproduce and check asks for the same discipline, so I believe typesetting and general-purpose use belong in one language. Where a choice is open, typesetting comes first, but features can belong even when typesetting has no use for them.

We wrote down where Topaz is heading in our [vision](https://topaz.ooo/en/vision). People and AI express intent, the specification settles what it means, and the compiler takes responsibility for running it efficiently.

If all we wanted was to build ATLAS, we could use existing languages and tools. What I want our business to make possible is the freedom to keep designing languages.

**We are not building Topaz to build ATLAS. We are building ATLAS so we can keep building Topaz.**

Every product we build with Topaz will move to Topaz 6. I want to keep working on the language regardless of how many people choose it. And if even one person chooses Topaz, I want it to be a language they can rely on.

Matt Park

## Use Topaz 5.21.3 today

Install the stable release from the [download page](https://topaz.ooo/en/download) and start with the [Topaz 5 manual](https://topaz.ooo/v5.21/en/docs/introduction). To check a release you downloaded, follow [VERIFY.md](VERIFY.md).

### Choose the full CLI or Core Kit

The [official Topaz download](https://topaz.ooo/en/download) and the [Core Kit downloads](dist/README.md) are different distributions. The official CLI is the complete 5.21.3 product described by the language manual. Core Kit 0.2.0 exposes the public compiler core through its own Topaz CLI, without the reference compiler or the Lispex evaluator. Use the [Core Kit command guide](core-kit/cli/README.md) for its command syntax. A locally built Kit is not an independently reproduced official CLI.

The [Core Kit download catalogue](core-kit/downloads.data) selects a specific archive for each supported host. Follow the [download guide](dist/README.md) for installation and availability. If you prefer not to download a prebuilt Kit, follow the source build below.

### Build the Kit from source

Install the Rust and Cargo version pinned in [the toolchain file](compiler/rust-toolchain.toml) (currently 1.96.0), plus your platform's native linker and SDK. On Windows, clone into a short folder such as `C:\src\topaz`, because long paths inside the checkout can make installation fail.

```sh
git clone https://github.com/studiohaze/topaz.git
cd topaz
./bootstrap            # Windows: .\bootstrap.cmd
```

The bootstrap writes the executable under `out/core-kit-bootstrap`. Run `./out/core-kit-bootstrap/topaz-core-kit --version` on Linux or macOS, or `.\out\core-kit-bootstrap\topaz-core-kit.exe --version` on Windows. Use that executable with `check --source examples/core-kit/hello.tpz` to check a bundled example. The [build guide](core-kit/BUILD.md) describes prerequisites and the two build paths. The [Core Kit command guide](core-kit/cli/README.md) documents the Kit rather than the full website CLI.

## Topaz and Lispex

[Lispex](https://github.com/studiohaze/lispex) is a language for business rules. Topaz 5.21 includes the evaluator for rules with explicit input and resource limits. See [Call Lispex Rules](https://topaz.ooo/v5.21/en/docs/guides/lispex-application). The 6.0 plan uses a separate WASM module inside a public host; consult [the 6.0 std.lispex reference](https://topaz.ooo/v6.0/en/docs/stdlib/std-lispex) for its availability.

## Podo and Prism

[Podo](https://podo.sh/) is a proposed SDK for building languages on Topaz. [Prism](https://podo.sh/prism) is a candidate design for its first language. Neither is a released toolchain. See [the proposal](https://topaz.ooo/en/podo) and [the licensing policy](https://topaz.ooo/en/license#podo).

## License

Topaz Core Kit files are released under the Apache License 2.0. The component terms and notices are in [LICENSE](LICENSE), [LICENSE-COMPONENTS.txt](LICENSE-COMPONENTS.txt), [NOTICE](NOTICE) and [SOURCE-COMPONENTS.json](SOURCE-COMPONENTS.json). Official 5.21 executables have separate terms. For 6.0, Studio Haze Inc. has adopted the [Topaz Community License 1.0](https://topaz.ooo/licenses/Topaz-Community-1.0.txt) for the compiler core, with Apache-2.0 for the public interfaces, specification, standard library and runtime. The license included in each distribution determines the terms for that version.
