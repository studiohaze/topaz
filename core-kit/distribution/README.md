# Core Kit distribution recipes

A recipe chooses a native target, the executable format, permitted system
libraries, and repository paths for the notices and companion files.
The four `*-release.json` recipes cover macOS arm64 and x86-64,
Windows x86-64, and Linux x86-64. Development recipes permit local assembly.
Only recipes with `releaseReady` set to true permit packaging a download.

Recipes use `topaz.core-kit-release-recipe/v2`. File mappings are sorted by
flat destination name, and system dependencies are sorted and unique. The
recipe and each mapped file must be regular files beneath the checkout.
Runtime companions belong under `runtime/<Rust-target>/`. The installer
starts the executable before unpacking companions, so every startup import
must be a declared system library. ELF and Mach-O dependency names retain
their loader identity, and PE dependency names use lowercase ASCII.

See the [release guide](../PAYLOADS.md) for packaging and the
[download guide](../../dist/README.md) for installation.
