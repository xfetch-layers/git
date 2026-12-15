# Code layout

[Structure index](../structure.md) · [Español](../../es/structure/02-code-layout.md)

## Repository layout

```text
git/
├── Cargo.toml
├── Cargo.lock
├── xfetch-layer.json
├── index.json
├── README.md
├── CHANGELOG.md
├── LICENSE
├── SECURITY.md
├── .gitignore
├── .github/
│   ├── dependabot.yml
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── scripts/
│   ├── generate_catalog.py
│   └── ci.sh
├── docs/
│   ├── README.md
│   ├── en/
│   │   ├── 01-overview.md
│   │   ├── 02-usage.md
│   │   ├── 03-command-contracts.md
│   │   ├── 04-development.md
│   │   ├── 05-testing.md
│   │   ├── 06-release.md
│   │   ├── 07-troubleshooting.md
│   │   ├── structure.md
│   │   ├── features/
│   │   │   └── git.md
│   │   └── structure/
│   │       ├── 01-architecture.md
│   │       ├── 02-code-layout.md
│   │       ├── 03-layer-and-release.md
│   │       ├── 04-development.md
│   │       └── 05-candidates-and-boundaries.md
│   └── es/
│       ├── 01-vision-general.md
│       ├── 02-uso.md
│       ├── 03-contratos-de-comandos.md
│       ├── 04-desarrollo.md
│       ├── 05-pruebas.md
│       ├── 06-publicacion.md
│       ├── 07-solucion-de-problemas.md
│       ├── estructura.md
│       ├── features/
│       │   └── git.md
│       └── structure/
│           ├── 01-architecture.md
│           ├── 02-code-layout.md
│           ├── 03-layer-and-release.md
│           ├── 04-development.md
│           └── 05-candidates-and-boundaries.md
└── src/
    ├── main.rs
    └── features/
        ├── mod.rs
        ├── feature.rs
        ├── layer.rs
        ├── util/
        │   ├── mod.rs
        │   ├── format.rs
        │   ├── fs.rs
        │   └── semver.rs
        └── git/
            ├── mod.rs
            ├── classify.rs
            ├── dispatch.rs
            ├── metadata.rs
            ├── context/
            │   ├── mod.rs
            │   ├── git.rs
            │   ├── status.rs
            │   ├── info.rs
            │   └── refs.rs
            ├── state/
            │   ├── mod.rs
            │   ├── status.rs
            │   ├── branch.rs
            │   ├── tags.rs
            │   ├── release.rs
            │   └── conflicts.rs
            ├── history/
            │   ├── mod.rs
            │   ├── since.rs
            │   ├── stash.rs
            │   ├── changelog.rs
            │   ├── diffstat.rs
            │   ├── contributors.rs
            │   └── shortlog.rs
            ├── workflow/
            │   ├── mod.rs
            │   ├── commit.rs
            │   ├── validate.rs
            │   └── hooks.rs
            ├── hygiene/
            │   ├── mod.rs
            │   ├── tracked_ignored.rs
            │   ├── ignore.rs
            │   ├── large.rs
            │   ├── binary.rs
            │   └── sniff.rs
            ├── workspace/
            │   ├── mod.rs
            │   ├── worktrees.rs
            │   └── submodules.rs
            └── remote/
                ├── mod.rs
                └── repo/
                    ├── mod.rs
                    ├── args.rs
                    ├── config.rs
                    ├── fetch.rs
                    ├── logo.rs
                    ├── model.rs
                    ├── parse.rs
                    ├── render.rs
                    └── logos/
                        └── *.txt
```

### `src/main.rs`

The entry point only calls `features::run()`.

### `src/features/`

- `feature.rs` defines the internal `Feature` trait.
- `layer.rs` reads `LayerRequest`, handles `command`, `describe`, `pre_fetch`
  and `post_render`, invokes the git feature and writes one `LayerResponse`.
- `git/mod.rs` wires the feature trait and command re-export.
- `git/dispatch.rs` maps subcommands to command modules.
- `git/metadata.rs` owns feature help and `describe` metadata.
- `git/classify.rs` classifies Conventional Commit subjects.
- `util/` holds path resolution, time, formatting and semver helpers.

The `git` feature is split by responsibility:

| Module | Responsibility |
| --- | --- |
| `context/` | Git runner, repository model, branch/status helpers |
| `state/` | `status`, `branch`, `tags`, `release`, `conflicts` |
| `history/` | `since`, `stash`, `changelog`, `diffstat`, `contributors` |
| `workflow/` | `commit`, `hooks` |
| `hygiene/` | `tracked-ignored`, `ignore`, `large`, `binary` |
| `workspace/` | `worktrees`, `submodules` |
| `remote/` | `repo` (read-only GitHub metadata and embedded logos) |

## Command surface

| Command | Purpose |
| --- | --- |
| `xfetch git` / `status` | Repository, branch, commit, status and upstream |
| `branch` | Local branches with upstream, ahead/behind and markers |
| `tags` | Tags, latest tag and commits since it |
| `release <version>` | Check clean worktree and release tag |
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
| `repo <owner/repo>` | Read-only GitHub repository metadata |

## Behavior

- Runs `git` from the layer request working directory.
- `status` fails outside a git repository; commands that cannot run report an
  empty result.
- Read-only: no commits, hook installation, git fetches or diff printing.
- One networked exception: `repo` performs a single bounded, read-only GitHub
  API request (plus an optional languages request); every other command stays
  offline.
- Output is bounded; long lists are capped.
- Missing upstream data is `none` in text and `null` in JSON.
- Every command accepts `--json`; validation errors exit with code `2`.
