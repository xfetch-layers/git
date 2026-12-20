# Development

[Structure index](../structure.md) · [Español](../../es/structure/04-development.md)

## Requirements

- Rust with edition 2024 support (CI uses stable).
- Git on `PATH` for local testing.
- xfetch 1.0.5 or newer to install and run the layer.
- Python 3 for `scripts/generate_catalog.py`.
- `rustfmt` and `clippy`.

## Adding a command

1. Choose the responsibility group under `src/features/git/` (`state`,
   `history`, `workflow`, `hygiene`, `workspace` or `remote`).
2. Implement the command there, reusing the shared `context` runner and
   repository model.
3. Register it in the git module façade:
   - the subcommand match in `src/features/git/dispatch.rs`;
   - help text and command metadata in `src/features/git/metadata.rs`;
   - the usage string in `src/features/git/mod.rs`.
4. Add the command file under its group and re-export it from the group
   `mod.rs`.
5. Add tests next to the command (`#[cfg(test)] mod tests`).
6. Add its documentation to `docs/en/features/git.md` and
   `docs/es/features/git.md` with the full command morphology, and extend
   `02-usage.md`/`02-uso.md` and `03-command-contracts.md`/
   `03-contratos-de-comandos.md`. Do not place Markdown files under
   `src/features/`.
7. Run `bash scripts/ci.sh`.

Do not edit `src/main.rs`, `src/features/layer.rs` or
`src/features/feature.rs` for a normal command. Do not add a new crate or
catalog entry for a command.

## Command contracts

Every command:

- runs `git` locally from the layer request working directory;
- accepts `-h`/`--help` and `--json`;
- prints results to stdout and diagnostics to stderr;
- returns exit code `2` for invalid arguments or validation errors;
- is read-only: no commits, hook installation, git fetches, checkouts, diffs or
  repository writes; every command is offline except `repo`, which performs
  read-only GitHub API lookups;
- bounds subprocess output and caps long lists;
- emits `none` for missing text data and `null` in JSON.

Group-specific contracts are detailed in
[Command contracts](../03-command-contracts.md). Notable points:

- `status` requires a repository and fails outside one; `branch` computes
  ahead/behind only with an upstream; `tags` marks semver tags; `release
  <version>` checks a clean worktree and `v<version>`/`<version>` tag and exits
  `2` when either fails; `conflicts` reports unresolved merge paths.
- `since`, `stash`, `changelog`, `diffstat` and `contributors` only read local
  history; invalid references exit `2`.
- `commit <message>` validates without creating commits (`--free` checks only
  structure); `hooks` reports state without installing hooks.
- `tracked-ignored`, `ignore`, `large` and `binary` never read secrets or upload
  file contents.
- `worktrees` and `submodules` are offline and read-only.
- `repo <owner/repo|url>` is the only networked command; it is bounded,
  read-only and uses `GH_TOKEN`/`GITHUB_TOKEN` only to raise the rate limit.

## Validation

```bash
bash scripts/ci.sh
```

It runs:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

## Local install

```bash
cargo build --release
xfetch layer install .
xfetch git --short
```

The direct path uses the working tree. A catalog install by name only sees
committed repository content:

```bash
xfetch layer install git
```

## Dependency model

`Cargo.toml` declares the published version:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
```

Production and released builds use the crates.io dependency above. Local
development can temporarily use a gitignored `.cargo/config.toml`; the path is
an example and depends on your workspace layout:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../path/to/xfetch-cli/api/crates/layer-api" }
```

CI generates the same patch from a sibling API clone.
