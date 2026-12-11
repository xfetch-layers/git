# Git layer structure

## One repository, one layer

`xfetch-layers/git` publishes **one layer** named `git`. It is installed
once:

```bash
xfetch layer install git
```

and exposes the top-level command:

```bash
xfetch git [status|branch|tags|conflicts|since|stash|changelog|diffstat|contributors|commit|hooks|tracked-ignored|ignore|large|binary|worktrees|submodules]
```

The repository, layer and command share the name `git`:

- repository: `xfetch-layers/git`
- layer name: `git`
- installed binary: `xfetch-layer-git`
- command: `xfetch git ...`

The core resolves the first top-level token as a layer name, so a layer can
only expose one top-level command. `xfetch git` exists because this repository
ships a layer named `git`, not because a `dev` layer was renamed.

## Why this model

- One install, one update, one version for the git surface.
- No `dev` prefix in every invocation.
- Independent catalog entry and release train.
- Shared JSON, help and tests inside one crate.
- The layer can grow its git subcommands without changing the core.

## Architecture and design pattern

The crate is a small **feature-first modular monolith**. The git domain is one
vertical slice under `src/features/git/`, split by responsibility:

1. **Module façade.** `git/mod.rs` exposes a small surface: the `GitFeature`,
   the usage string, the command metadata and `execute`. Submodules stay
   private so refactors remain local.
2. **One responsibility per module.** `context/` owns the git runner and the
   repository model; `state/` owns status/branch/tags/conflicts; `history/`
   owns since/stash/changelog/diffstat/contributors; `workflow/` owns
   commit/hooks; `hygiene/` owns tracked-ignored/ignore/large/binary; and
   `workspace/` owns worktrees/submodules.
3. **Command pattern.** `GitFeature` implements the internal `Feature` trait
   (`name`, `summary`, `run`, `describe`) and exposes a `static FEATURE`. The
   layer runner reads `LayerRequest`, handles `command`/`describe`/hooks and
   delegates to the feature.
4. **Collect → model → render.** Commands run bounded `git` subprocesses,
   build a small JSON model and render text or `--json` output. Parsers and
   validators are separate from IO.

Conventions:

- Tests live next to the module they exercise in `#[cfg(test)] mod tests`.
- Limits and constants live in the module that owns them.
- `main.rs`, `layer.rs` and `feature.rs` stay thin.
- `util/` is split by concern (`fs`, `semver`) and re-exported through a
  façade.

## Repository layout

```text
git/
├── Cargo.toml
├── Cargo.lock
├── xfetch-layer.json
├── index.json
├── README.md
├── CHANGELOG.md
├── .gitignore
├── .github/workflows/ci.yml
├── scripts/
│   ├── generate_catalog.py
│   └── ci.sh
├── docs/
│   ├── README.md
│   ├── en/structure.md
│   └── es/estructura.md
└── src/
    ├── main.rs
    └── features/
        ├── mod.rs
        ├── feature.rs
        ├── layer.rs
        ├── util/
        │   ├── mod.rs
        │   ├── fs.rs
        │   └── semver.rs
        └── git/
            ├── mod.rs
            ├── README.md
            ├── context/
            │   ├── mod.rs
            │   ├── git.rs
            │   ├── status.rs
            │   ├── info.rs
            │   └── refs.rs
            ├── state/mod.rs
            ├── history/mod.rs
            ├── workflow/mod.rs
            ├── hygiene/mod.rs
            └── workspace/mod.rs
```

### `src/main.rs`

The entry point only calls `features::run()`.

### `src/features/`

- `feature.rs` defines the internal `Feature` trait.
- `layer.rs` reads `LayerRequest`, handles `command`, `describe`, `pre_fetch`
  and `post_render`, invokes the git feature and writes one `LayerResponse`.
- `git/mod.rs` dispatches subcommands and owns feature help and metadata.
- `util/` holds path resolution, time and semver helpers.

## Command surface

| Command | Purpose |
| --- | --- |
| `xfetch git` / `status` | Repository, branch, commit, status and upstream |
| `branch` | Local branches with upstream, ahead/behind and markers |
| `tags` | Tags, latest tag and commits since it |
| `conflicts` | Files with unresolved merge conflicts |
| `since [ref]` | Commits, files and authors since a reference |
| `stash` | Stash entries |
| `changelog` | Draft a changelog from conventional commits |
| `diffstat [ref]` | Changed files and lines since a ref or the working tree |
| `contributors` | Top authors by commit count |
| `commit <msg>` | Validate a commit message |
| `hooks` | Git hooks and their state |
| `tracked-ignored` | Tracked files that match `.gitignore` |
| `ignore <path>` | Explain which `.gitignore` rule matches a path |
| `large` | Largest tracked files |
| `binary` | Tracked binary files |
| `worktrees` | Worktrees, branches and state |
| `submodules` | Submodules and their state |

All commands accept `--json`. Validation errors exit with code `2`.

## Behavior

- Runs `git` from the layer request working directory.
- `status` fails outside a git repository; commands that cannot run report an
  empty result.
- Read-only: no commits, hook installation, network access or diff printing.
- Output is bounded; long lists are capped.
- Missing upstream data is `none` in text and `null` in JSON.

## Candidate git utilities

The first batch is implemented: `conflicts`, `diffstat`, `contributors`,
`ignore`, `worktrees` and `submodules`. Remaining read-only additions that fit
this layer and do not overlap `dev` or `security`:

| Candidate | Command | Notes |
| --- | --- | --- |
| Activity | `xfetch git activity` | Commit counts per period from local history. |
| Hotspots | `xfetch git hotspots` | Most frequently changed files. |
| LFS | `xfetch git lfs` | LFS files and pointers, offline. |
| Shallow | `xfetch git shallow` | Shallow clone state. |
| Sparse checkout | `xfetch git sparse` | Sparse-checkout state. |

The `security` layer owns inventory, hashing, signing, secrets, file metadata
and SSH keys. This layer must not read secrets or report security metadata.

## Manifest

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

## Validation

```bash
bash scripts/ci.sh
```

The script runs `cargo fmt --check`, `cargo clippy --all-targets -D warnings`,
`cargo test`, the catalog generator check and a JSON syntax check.
