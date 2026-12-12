# Git development

This page covers the day-to-day development workflow for the `git` layer. The
architecture and module layout are documented in
[Layer structure](structure.md); this page focuses on building, extending and
validating the layer.

## Requirements

- Rust with edition 2024 support (CI uses stable).
- Git on `PATH` for local testing.
- xfetch 1.0.5 or newer to install and run the layer.
- Python 3 for `scripts/generate_catalog.py`.
- `rustfmt` and `clippy`.

## Build and install locally

```bash
cargo build --release
xfetch layer install .
xfetch git --short
```

`xfetch layer install .` builds the working tree and installs the native
binary. A catalog install by name only sees committed repository content.
Because the catalog route for this repository is not published yet, install
from the repository explicitly:

```bash
xfetch layer install git --repo https://github.com/xfetch-layers/git.git
```

The published dependency is `xfetch-layer-api = "0.3.3"` from crates.io. During
multi-repo development you can patch it to a local API checkout with a
gitignored `.cargo/config.toml`:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
```

## Adding a command

1. Choose the responsibility group under `src/features/git/` (`state`,
   `history`, `workflow`, `hygiene` or `workspace`).
2. Implement the command there, reusing the shared `context` runner and
   repository model.
3. Register it in `src/features/git/mod.rs`:
   - the subcommand dispatch match;
   - the help text and command metadata;
   - the usage string.
4. Add tests next to the module (`#[cfg(test)] mod tests`).
5. Update the feature README, `02-usage.md` and `03-command-contracts.md`.
6. Run `bash scripts/ci.sh`.

Do not edit `src/main.rs`, `src/features/layer.rs` or
`src/features/feature.rs` for a normal command. Do not add a new crate or
catalog entry for a command.

## Module conventions

- `context/` owns the bounded `git` runner and repository model.
- Command groups own their parsers, rendering and tests.
- Keep `main.rs`, `layer.rs`, `feature.rs` and `mod.rs` thin; `git/mod.rs`
  dispatches and owns help/describe metadata.
- Constants and limits live in the module that owns them.
- Keep commands read-only and offline. Never print diffs, modify the worktree,
  install hooks or access the network.
- Missing upstream data is `none` in text and `null` in JSON.

## Local validation

```bash
bash scripts/ci.sh
```

See [Testing](05-testing.md) for the individual commands and
[Release](06-release.md) for the release checklist.
