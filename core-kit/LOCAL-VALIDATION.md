# Native build and installation

Use the native Rust/Cargo 1.96.0 toolchain and linker. Build from the selected
source with the bootstrap, then use the resulting Kit to build and package
the release candidate as described in [PAYLOADS.md](PAYLOADS.md).

Record the exact source commit, native target, build exit status and any
runtime prerequisite. For a published candidate, install the archive on
the target host using the catalogue entry for that release. The download
adapter is intended to work on hosts without Rust or Cargo.
