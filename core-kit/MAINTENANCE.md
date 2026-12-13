# Maintaining the CLI inputs

`cli/REQUEST.json` maps the compiler's logical source paths to checkout
files. `cli/initial/request.json` holds a closed compiler request. Bootstrap
reads the mappings and supplies the current source text. Standard modules
come from the canonical compiler seed and any additional modules under
`cli/std/`.

After adding, renaming or removing a CLI source file, use an existing Kit
from this checkout to refresh both metadata files.

```sh
./out/core-kit-bootstrap/topaz-core-kit kit refresh
```

Add `--check` to report outdated metadata without replacing either file.
The command compiles a proposed snapshot to check its callable interface
before writing it. The refresh lock and previous copies are stored under
`out/core-kit-refresh/`. Each run keeps the backup files and a record of
whether the replacements completed. If a refresh is interrupted, inspect
those files before clearing its lock and retrying.

The [release guide](PAYLOADS.md) covers the download catalogue and release
packaging.
