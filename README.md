# xfetch git layer

[![CI](https://github.com/xfetch-layers/git/actions/workflows/ci.yml/badge.svg?branch=main&event=push)](https://github.com/xfetch-layers/git/actions/workflows/ci.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0-only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Git repository state, history and hygiene for xfetch, packaged as one
installable layer. The layer is published from the `xfetch-layers/git`
repository under the top-level command `git`.

```bash
xfetch layer install git
xfetch git --short
xfetch git branch --json
xfetch git changelog --since v0.1.0
xfetch git large --limit 10 --threshold 256
xfetch git ignore target/debug
xfetch git diffstat v0.1.0
xfetch git worktrees
xfetch git repo rust-lang/rust
```

## Commands

| Command | Description |
| --- | --- |
| `xfetch git` / `xfetch git status` | Repository, branch, commit, status and upstream |
| `xfetch git branch` | Local branches with upstream, ahead/behind and markers |
| `xfetch git tags` | Tags, latest tag and commits since it |
| `xfetch git conflicts` | Files with unresolved merge conflicts |
| `xfetch git since [ref]` | Commits, files and authors since a reference |
| `xfetch git stash` | Stash entries |
| `xfetch git changelog` | Draft a changelog from conventional commits |
| `xfetch git diffstat [ref]` | Changed files and lines since a ref or the working tree |
| `xfetch git contributors` | Top authors by commit count |
| `xfetch git commit <msg>` | Validate a commit message |
| `xfetch git hooks` | Git hooks and their state |
| `xfetch git tracked-ignored` | Tracked files that match `.gitignore` |
| `xfetch git ignore <path>` | Explain which `.gitignore` rule matches a path |
| `xfetch git large` | Largest tracked files |
| `xfetch git binary` | Tracked binary files |
| `xfetch git worktrees` | Worktrees, branches and state |
| `xfetch git submodules` | Submodules and their state |
| `xfetch git repo <owner/repo>` | GitHub repository metadata with the predominant-language block-art logo |

Every command accepts `--json`. `status` also accepts `--short`; `large`
accepts `--limit`/`--threshold`; `binary`, `diffstat` and `contributors`
accept `--limit`; `since`, `changelog`, `diffstat` and `contributors` accept a
reference; and `commit` accepts `--free`. `repo` shows the logo and Nerd Font
glyphs by default and accepts `--no-logo`, `--no-glyphs`, `--gap N` and
`--width N`; run `xfetch git repo --help` for the layout environment variables.

Each command owns its help:

```bash
xfetch git --help
xfetch git since --help
xfetch git commit --help
```

## Documentation

- [Documentation index](docs/README.md)
- [Layer structure (English)](docs/en/structure.md)
- [Estructura de la capa (Español)](docs/es/estructura.md)
- [Feature reference](src/features/git/README.md)

## Safety

The layer is read-only. Every command is offline except `xfetch git repo`,
which makes a single read-only HTTPS request to `api.github.com`. It never
modifies the repository, installs hooks, fetches git remotes or prints diffs.
Output is bounded and long lists are capped.
