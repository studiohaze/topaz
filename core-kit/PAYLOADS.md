# Preparing Core Kit releases

Core Kit packages the successful native build for each target. Use the
pinned Rust/Cargo toolchain and that target's release recipe. Keep the
source revision and build output together through assembly and packaging.

## Build and assemble

From the selected source checkout, run `./bootstrap` or `bootstrap.cmd`.
Configure the existing path remapping helper before building through the
native CLI. For example, on Apple silicon:

```sh
kit=./out/core-kit-bootstrap/topaz-core-kit
TOPAZ_REMAP_SOURCE=$(pwd -P)
TOPAZ_REMAP_TARGET="$TOPAZ_REMAP_SOURCE/compiler/target"
TOPAZ_REMAP_GENERATED="$TOPAZ_REMAP_SOURCE/out/release-build"
TOPAZ_REMAP_WRAPPER_DIRECTORY="$TOPAZ_REMAP_SOURCE/core-kit"
. ./core-kit/release-remap.sh
"$kit" kit build --out-dir out/release-build
"$kit" kit payload-assemble --build-dir out/release-build \
  --recipe core-kit/distribution/macos-aarch64-release.json \
  --out-dir out/release-candidate
```

Use `macos-x86_64-release.json`, `linux-x86_64-release.json` or
`windows-x86_64-release.json` on the corresponding host. For Windows, run the native Kit from PowerShell after configuring the same
path remapping:

```powershell
$root = (Get-Location).Path
$out = Join-Path $root 'out/release-build'
. ./core-kit/release-remap.ps1 -SourceRoot $root `
  -TargetDirectory (Join-Path $root 'compiler/target') `
  -GeneratedDirectory $out -WrapperDirectory (Join-Path $root 'core-kit')
.\out\core-kit-bootstrap\topaz-core-kit.exe kit build --out-dir $out
```

Assembly accepts a completed `kit build` output. The recipe supplies the
permitted system imports and the mappings for notices and companions.

## Pack and publish

Use the same native Kit to pack the assembled candidate. Supply the commit
being built and the release tag that will be signed for that commit.

```sh
"$kit" kit payload-pack --payload-dir out/release-candidate \
  --out-dir out/release-archive --repository studiohaze/topaz \
  --tag core-kit-5.21.3.1 --source-commit "$(git rev-parse HEAD)"
```

The output contains `topaz-core-kit-<target>.tar.gz` and `downloads.data`
with the corresponding catalogue row. Publish the reviewed archive for each
target on the signed release tag. Combine the generated rows into the
checkout catalogue in target order. Each row has seven fields.

```text
target|repository|tag|sourceCommit|assetName|assetBytes|assetSha256
```

Installers check the exact archive length and SHA-256 before starting the
installer inside the archive. Keep release tags and their published assets
fixed so a tag continues to select the same installed version.

## Archive format

The Kit uses flat ustar inside gzip stored blocks. It admits regular files
with portable names and checks headers, sizes, alignment, modes and member
uniqueness before extraction. The uncompressed archive is limited to
256 MiB, and the received archive to 512 MiB. A release executable must
start using the declared system libraries before companions are unpacked.
See the [download guide](../dist/README.md) for installation.
