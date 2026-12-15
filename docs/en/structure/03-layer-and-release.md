# Layer and release

[Structure index](../structure.md) · [Español](../../es/structure/03-layer-and-release.md)

## Layer manifest

`xfetch-layer.json` at the repository root:

```json
{
  "manifest_version": 1,
  "name": "git",
  "version": "0.2.0",
  "description": "Git repository state, history and hygiene for xfetch",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.3.3",
  "min_xfetch_version": "1.0.5",
  "limits": {
    "timeout_ms": 30000,
    "memory_mb": 64,
    "output_kb": 128,
    "host_call_kb": 64
  }
}
```

The repository, manifest name, install name and binary name all use `git`:

```text
xfetch-layer-git
```

## Catalog entry

`index.json` contains exactly one entry:

```json
{
  "schema_version": 1,
  "catalog_version": "0.1.0",
  "entries": [
    {
      "name": "git",
      "description": "Git repository state, history and hygiene for xfetch",
      "version": "0.2.0",
      "kind": "layer",
      "runtime": "native",
      "path": ".",
      "install": "git",
      "sdk_version": "0.3.3",
      "min_xfetch_version": "1.0.5"
    }
  ]
}
```

`path` is `.` because the repository root is the layer source. `catalog_version`
is the catalog document version, independent from the layer version.

Generate it with:

```bash
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## Version sources

The layer version must agree in:

- `Cargo.toml` (`package.version`)
- `xfetch-layer.json` (`version`)
- `index.json` (`entries[0].version`)

The current layer version is **0.2.0**. Bump the minor for a new command or
behavior change and the patch for fixes. Keep `sdk_version` (`0.3.3`) and
`min_xfetch_version` (`1.0.5`) accurate in the manifest and catalog entry. Do
not create a new catalog entry for a command.

## Release checklist

1. Bump `version` in `Cargo.toml` and `xfetch-layer.json`.
2. Regenerate the catalog with `python3 scripts/generate_catalog.py`.
3. Update `CHANGELOG.md` with the release date and changes.
4. Run `bash scripts/ci.sh`.
5. Commit the version, changelog and index changes to `dev`.
6. Create and push the tag (`vX.Y.Z`) on `main` and publish the release.
   `release.yml` is manual (`workflow_dispatch`), only runs on `main`, validates
   the tag against the version files and uploads `tar.gz` artifacts with sha256
   sums for Linux, macOS and Windows.
7. Verify the route resolves from `xfetch-layers/catalog` with
   `xfetch layer install git`, and optionally check Git readiness with
   `xfetch git release <version>`.
