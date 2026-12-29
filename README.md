# Topaz

Topaz is a general-purpose programming language with typesetting built in.

**Topaz 6.0 has been released, and we recommend using it instead of 5.21.** Topaz 6.0 and later are available only from the official website, [topaz.ooo](https://topaz.ooo).

- [Download Topaz](https://topaz.ooo/en/download)
- [Read the documentation](https://topaz.ooo/en/docs)
- [Migrate from Topaz 5.21 to 6.0](https://topaz.ooo/v6.0/en/docs/tools/migration)

This repository archives Topaz 5.21. It preserves 5.21.3, the final 5.21 release, together with its public compiler source and bootstrap seed. It does not include Topaz 6.0 or later.

## A note from Matt

Hi, I'm Matt Park, the creator of Topaz.

In Topaz 5.21, we put self-hosting and stability first. The public compiler core is written in Topaz, and its Rust output can be regenerated from the public seed and compared byte for byte. I'm keeping the final version and its seed here so that anyone can still check this for themselves.

Making the compiler and the programs it generates faster took structural changes, so we redesigned the language around its specification and built a new compiler engine. The result is Topaz 6.0, and it's the version I recommend.

Typesetting demands determinism. The same manuscript, fonts and settings should produce the same pages in a supported environment, down to the last line break. Any field that relies on reproducible, verifiable results needs the same discipline, so I believe typesetting and general-purpose use belong in one language. When there's a trade-off, typesetting comes first, but a feature doesn't have to serve typesetting to belong in the language.

We wrote down where Topaz is heading in our [vision](https://topaz.ooo/en/vision). People and AI express intent, the specification settles what it means, and the compiler takes responsibility for running it efficiently.

If all we wanted was to build ATLAS, we'd just use existing languages and tools. What I want our business to make possible is the freedom to keep designing languages.

**We are not building Topaz to build ATLAS. We are building ATLAS so we can keep building Topaz.**

Every product we build with Topaz will move to Topaz 6. I want to keep working on the language regardless of how many people choose it. And if even one person chooses Topaz, I want it to be a language they can rely on.

We no longer work in this repository. From 6.0 on, you'll find Topaz at [topaz.ooo](https://topaz.ooo).

Matt Park

## Topaz 6.0 vs. 5.21.3

| Program | 5.21.3 | 6.0 | Speedup |
| --- | ---: | ---: | ---: |
| Array filtering and transformation with lambdas | 2,391 ms | 261 ms | 9.2× |
| Prime search up to 3,000,000 | 680 ms | 119 ms | 5.7× |
| Word frequency counting with a map | 446 ms | 115 ms | 3.9× |
| Matrix multiplication | 203 ms | 82.3 ms | 2.5× |
| String splitting and record construction | 609 ms | 287 ms | 2.1× |
| Recursive function calls (`fibonacci(32)`) | 285 ms | 242 ms | 1.2× |

Each figure is the median execution time of five runs of a release build, measured on December 26, 2026 on the same MacBook Pro (M1 Pro, 16 GB RAM). Peak memory for the first program fell from 719 MB to 44.4 MB. Release builds went from 36–39 seconds to 0.8–1.7 seconds.

Some operations take longer in 6.0, such as the first `topaz run` of a short program. The [development log](https://topaz.ooo/en/history/6.0) lists those results, along with the source code of every program and the benchmark setup.

## What's in this repository

- [Topaz 5.21.3 release files](https://github.com/studiohaze/topaz/releases/tag/v5.21.3): signed executables, checksums and the bootstrap seed
- [core-kit/BUILD.md](core-kit/BUILD.md): how to build the 5.21 Core Kit from this source
- [VERIFY.md](VERIFY.md): how to check the 5.21.3 release attestation
- [benchmarks](benchmarks): the 5.21 benchmark programs and how they were measured

The Core Kit exposes the public 5.21 compiler core through its own CLI, without the reference compiler or the Lispex evaluator. The language is documented in the [Topaz 5 manual](https://topaz.ooo/v5.21/en/docs/introduction).

The repository is read-only and doesn't accept issues or pull requests. Please send questions, bug reports and security reports to support@topaz.ooo.

## License

Topaz Core Kit files are released under the Apache License 2.0. The component terms and notices are in [LICENSE](LICENSE), [LICENSE-COMPONENTS.txt](LICENSE-COMPONENTS.txt), [NOTICE](NOTICE) and [SOURCE-COMPONENTS.json](SOURCE-COMPONENTS.json). Official executables carry separate terms. Check the license included with each distribution for what applies to that version. For Topaz 6.0, see the [license page](https://topaz.ooo/en/license).
