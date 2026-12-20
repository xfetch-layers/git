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
binary. A catalog install by name only sees committed repository content:

```bash
xfetch layer install git
```

Production and released builds use `xfetch-layer-api = "0.3.3"` from
crates.io. During multi-repo development you can temporarily patch it to a
local API checkout with a gitignored `.cargo/config.toml`; the path below is
only an example and depends on your workspace layout:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../path/to/xfetch-cli/api/crates/layer-api" }
```

Do not commit local overrides: production must resolve the crate from
crates.io.

## Adding a command

1. Choose the responsibility group under `src/features/git/` (`state`,
   `history`, `workflow`, `hygiene`, `workspace` or `remote`).
2. Implement the command there, reusing the shared `context` runner and
   repository model.
3. Register it in the git module façade:
   - the subcommand match in `src/features/git/dispatch.rs`;
   - help text and command metadata in `src/features/git/metadata.rs`;
   - the usage string in `src/features/git/mod.rs`.
4. Add the command file under its group (`state/`, `history/`, `workflow/`,
   `hygiene/`, `workspace/` or `remote/`) and re-export it from the group
   `mod.rs`.
5. Add tests next to the command (`#[cfg(test)] mod tests`).
6. Update `docs/en/features/git.md` and `docs/es/features/git.md` with the full
   command morphology, and extend `02-usage.md`/`02-uso.md` and
   `03-command-contracts.md`/`03-contratos-de-comandos.md`. Do not place
   Markdown files under `src/features/`.
7. Run `bash scripts/ci.sh`.

Do not edit `src/main.rs`, `src/features/layer.rs` or
`src/features/feature.rs` for a normal command. Do not add a new crate or
catalog entry for a command.

## Module conventions

- `context/` owns the bounded `git` runner and repository model.
- Command groups own one file per command plus a thin `mod.rs` façade.
- No Markdown files live under `src/`: the feature reference is
  `docs/en/features/git.md` and `docs/es/features/git.md`, and structure
  chapters live under `docs/<lang>/structure/`.
- Keep `main.rs`, `layer.rs`, `feature.rs` and `mod.rs` thin; `git/mod.rs`
  wires the feature, `dispatch.rs` routes and `metadata.rs` owns help/describe.
- Constants and limits live in the module that owns them.
- Keep commands read-only. Never print diffs, modify the worktree or install
  hooks. Keep commands offline except the explicit `remote/repo` metadata
  lookup, which must stay bounded and read-only.
- `remote/repo` keeps one block-art logo per language under `remote/repo/logos/`.
  Use only spaces and the half-block characters `█`, `▀` and `▄`, at most 24
  columns and 12 lines, with no trailing spaces; they are embedded at compile
  time. The art is generated from official vector logos (Simple Icons/Logos via
  Iconify) at development time; trademarks belong to their owners.
- Missing upstream data is `none` in text and `null` in JSON.

## Local validation

```bash
bash scripts/ci.sh
```

See [Testing](05-testing.md) for the individual commands and
[Release](06-release.md) for the release checklist.
