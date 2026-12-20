# Topaz

Topaz is a general-purpose programming language with typesetting built in.

[Website](https://topaz.ooo) · [Download](https://topaz.ooo/en/download) · [Documentation](https://topaz.ooo/en/docs) · [Roadmap](https://topaz.ooo/en/roadmap) · [Licenses](https://topaz.ooo/en/license)

## About this repository

The home of Topaz is topaz.ooo. Releases, documentation and support are all there, and the site does not link to this repository.

This repository published the Core Kit source for Topaz 5.21. Topaz 6.0 and later do not use it. From 6.0, the official executable verifies its own compiler seed, and release files, checksums, signatures and the seed are published only as signed downloads from topaz.ooo.

The repository stays available as the record of the 5.21 line. It is read-only and takes no new issues or pull requests. Please send questions, bug reports and security reports to support@topaz.ooo.

## Topaz 5.21

The official 5.21 releases are on the [5.21 download page](https://topaz.ooo/v5.21/en/download), and the [Topaz 5 manual](https://topaz.ooo/v5.21/en/docs/introduction) describes the language.

The files here describe 5.21 as it was published.

- [VERIFY.md](VERIFY.md) explains how to check the 5.21.3 release attestation.
- [core-kit/BUILD.md](core-kit/BUILD.md) explains how to build the 5.21 Core Kit from this source.
- [benchmarks](benchmarks) holds the 5.21 benchmark programs and their method.

The Core Kit is a separate distribution from the official CLI. It exposes the public 5.21 compiler core through its own CLI, without the reference compiler or the Lispex evaluator. A locally built Kit is not an independently reproduced official CLI.

## License

Topaz Core Kit files are released under the Apache License 2.0. The component terms and notices are in [LICENSE](LICENSE), [LICENSE-COMPONENTS.txt](LICENSE-COMPONENTS.txt), [NOTICE](NOTICE) and [SOURCE-COMPONENTS.json](SOURCE-COMPONENTS.json). Official executables have separate terms. The license included in each distribution determines the terms for that version.
