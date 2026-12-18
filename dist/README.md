# Core Kit downloads

[Build Core Kit from source](../core-kit/BUILD.md#bootstrap-without-a-prebuilt-kit) for this
checkout, or install the release archive its
[catalogue](../core-kit/downloads.data) lists for your platform. For the full
Topaz distribution instead of Core Kit, use the [official download page](https://topaz.ooo/en/download). The source
build puts the executable under `out/core-kit-bootstrap`.

## Install the Kit selected by your checkout

When the catalogue lists a GitHub Release asset for your platform, the
following commands install and run it.

```sh
./install-core-kit
./topaz --version
```

```powershell
.\install-core-kit.cmd
.\topaz.cmd --version
```

The explicit installer reads `core-kit/downloads.data`, detects the native
target and selects its one pinned release asset. A target without a catalogue
entry fails before making a network request and points to the
[source build](../core-kit/BUILD.md). It does not select a moving latest
release or download the website's full CLI.

On Linux and macOS, installation uses `curl`, `tar` and either `sha256sum`
or `shasum`, plus ordinary shell tools. Windows uses Windows PowerShell 5.1
or later, its .NET runtime and `tar.exe`. The checked-in helpers must be
permitted by the host's script policy. The entry points honor that policy
without changing it. Python, Node, jq and the GitHub CLI are not required.

You can supply an already downloaded archive instead of requesting it from
GitHub.

```sh
./install-core-kit --archive /path/to/topaz-core-kit-x86_64-unknown-linux-gnu.tar.gz
```

```powershell
.\install-core-kit.cmd --archive C:\Downloads\topaz-core-kit-x86_64-pc-windows-msvc.tar.gz
```

Both forms verify the same catalogue entry for the target and release.

## Target names and system requirements

The catalogue uses the following native target names.

| Target | Host family | CPU | Executable |
| --- | --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux | x86-64 | `topaz-core-kit` |
| `aarch64-unknown-linux-gnu` | Linux | ARM64 | `topaz-core-kit` |
| `x86_64-pc-windows-msvc` | Windows | x86-64 | `topaz-core-kit.exe` |
| `aarch64-pc-windows-msvc` | Windows | ARM64 | `topaz-core-kit.exe` |
| `x86_64-apple-darwin` | macOS | x86-64 | `topaz-core-kit` |
| `aarch64-apple-darwin` | macOS | Apple silicon | `topaz-core-kit` |

A catalogue row determines availability for a checkout. This naming table
does not promise that every target has a published asset. The selected
release recipe describes its platform requirements. An OS family and CPU name alone do not
establish a minimum OS version or runtime ABI.

The release executable starts using only the platform libraries declared by
that release. Payload companions are installed after this first run. A Windows
release records any required Visual C++ runtime among its platform
requirements. Before publication, validate its first run on a machine without
Rust or Visual Studio and record any separately installed runtime.

## Update or switch a checkout

The catalogue selects a named release for the current target. Run the
installer after switching to a checkout with a new release tag. You can use
`--archive` with a local copy of the selected download.

## Installed layout

The installers verify the downloaded archive's length and SHA-256 before
starting its executable. The Kit extracts the archive into a staging
folder and moves the finished installation into
`out/core-kit-installed/<target>/release-<tag>/`. Older installed versions
remain available to checkouts whose catalogue selects them.

`topaz` and `topaz.cmd` start the executable in the selected directory
without accessing the network. To reinstall a damaged version, move its
version directory aside and rerun the installer. `kit install --check`
reports the location of the selected installation.

See the [release guide](../core-kit/PAYLOADS.md) to prepare a signed release.
