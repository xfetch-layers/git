# Git layer overview

`xfetch-layers/git` publishes one installable native xfetch layer named `git`.
It adds repository inspection commands under the top-level command:

```bash
xfetch git
xfetch git status
xfetch git branch --json
xfetch git changelog --since v0.1.0
```

Until the catalog route for this repository is published, install it
explicitly:

```bash
xfetch layer install git --repo https://github.com/xfetch-layers/git.git
```

## Command groups

| Group | Commands | Purpose |
| --- | --- | --- |
| State | `status`, `branch`, `tags`, `conflicts` | Repository context, branches, tags and conflicts |
| History | `since`, `stash`, `changelog`, `diffstat`, `contributors` | Local history, changed files, authors and changelog drafting |
| Workflow | `commit`, `hooks` | Commit-message validation and hook state |
| Hygiene | `tracked-ignored`, `ignore`, `large`, `binary` | Ignore rules, tracked files and binary/large files |
| Workspace | `worktrees`, `submodules` | Worktrees and submodule state |

All commands accept `--json`. The layer is read-only and offline: it never
commits, installs hooks, fetches remotes, checks out worktrees or prints diffs.

## Requirements

- xfetch 1.0.5 or newer.
- Git installed and available on `PATH`.
- A native `xfetch-layer-git` binary installed under
  `~/.config/xfetch/layers/` (or discovered through `XFETCH_LAYER_DEV_DIR` or
  `PATH`).
- Run it inside a Git worktree for commands that need a repository. Commands
  that cannot run report an empty result rather than modifying anything.

## Quick start

```bash
xfetch git --short
xfetch git branch --json
xfetch git tags
xfetch git since v0.1.0
xfetch git changelog --since v0.1.0
xfetch git large --limit 10 --threshold 256
xfetch git ignore target/debug
```

Every command owns its help:

```bash
xfetch git --help
xfetch git since --help
xfetch git commit --help
```

## Scope and boundaries

- `git` inspects repository state, history and hygiene. It does not build,
  test or audit the project; that belongs to the `dev` layer.
- It does not hash files, sign reports or collect security inventories; that
  belongs to the `security` layer.
- It never reads secrets, prints diffs or modifies the index, commits, tags,
  hooks or worktrees.
- Output is bounded and long lists are capped. Missing upstream data is `none`
  in text and `null` in JSON.

## Documentation map

- [Usage](02-usage.md)
- [Command contracts](03-command-contracts.md)
- [Development](04-development.md)
- [Testing](05-testing.md)
- [Release](06-release.md)
- [Troubleshooting](07-troubleshooting.md)
- [Layer structure](structure.md)
- [Feature reference](../../src/features/git/README.md)
