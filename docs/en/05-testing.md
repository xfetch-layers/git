# Git testing

The `git` layer is validated locally and in CI. Tests live next to the command
file they exercise under `#[cfg(test)] mod tests`.

## Local checks

Run the full local CI:

```bash
bash scripts/ci.sh
```

It executes:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

Individual commands:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --nocapture
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## What is covered

- Parsers for each command's `git` output, including empty and malformed lines.
- State commands (`status`, `branch`, `tags`, `release`, `conflicts`).
- History commands (`since`, `stash`, `changelog`, `diffstat`,
  `contributors`).
- Workflow validation (`commit`, `hooks`).
- Hygiene (`tracked-ignored`, `ignore`, `large`, `binary`).
- Workspace state (`worktrees`, `submodules`).
- JSON and text output paths.
- Catalog generation parity and JSON syntax.
- The layer protocol through the shared `Feature`/`LayerResponse` behavior; the
  layer does not have a separate `tests/` crate.

## CI

`.github/workflows/ci.yml` runs on pushes to `main` and pull requests to `main`
or `dev`. It runs on Ubuntu with a sibling checkout of `xfetch-cli/api` at
`dev`, patches `xfetch-layer-api` to that checkout, installs Rust stable with
`rustfmt` and `clippy`, and runs `scripts/ci.sh`.

The catalog check fails if `index.json` is out of date relative to
`xfetch-layer.json` and the generator.

## Adding tests

- Put tests in the module they exercise with `#[cfg(test)] mod tests`.
- Cover success, empty results, missing upstream and invalid input.
- Validation failures should assert exit code `2` and a useful message.
- Parse JSON output and assert keys/values instead of comparing whole blobs.
- Keep fixtures small and local to the test.

## Troubleshooting test runs

- Tests that call `git` need a Git binary on `PATH`.
- Catalog check failures mean `index.json` is stale; run
  `python3 scripts/generate_catalog.py`.
- Clippy warnings are treated as errors; fix them before committing.
