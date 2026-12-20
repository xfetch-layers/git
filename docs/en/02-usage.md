# Git layer usage

This page lists every command, option and output mode exposed by the `git`
layer. Commands run locally from the layer request working directory:

```bash
xfetch git [command] [options]
```

For the complete morphology of every command (arguments, options, defaults,
output and JSON contracts), see the feature reference:
[git feature](features/git.md).

## Conventions

- `xfetch git --help` prints the command list; `xfetch git <command> --help`
  prints command help.
- Every command accepts `--json`.
- Global xfetch flags go before the layer name; command flags follow the
  command:
  `xfetch --json git branch` is global JSON, while `xfetch git branch --json`
  is the command's JSON output.
- Paths are resolved against the layer request working directory (the directory
  where xfetch was invoked).
- Human-readable output goes to stdout; diagnostics go to stderr.
- Exit code `0` means success; `2` means invalid arguments or validation
  errors.
- Missing upstream data is `none` in text and `null` in JSON.
- The layer is read-only. It never modifies the repository, installs hooks,
  fetches git remotes or prints diffs. Every command is offline except `repo`,
  which performs one read-only request to `api.github.com`.

## Command index

```text
xfetch git [status] [--json|--short]
xfetch git branch [--json]
xfetch git tags [--json]
xfetch git release <version> [--json]
xfetch git conflicts [--json]
xfetch git since [<ref>] [--json]
xfetch git stash [--json]
xfetch git changelog [--since <ref>] [--json]
xfetch git diffstat [<ref>] [--limit <N>] [--json]
xfetch git contributors [--since <ref>] [--limit <N>] [--json]
xfetch git commit <message> [--free] [--json]
xfetch git hooks [--json]
xfetch git tracked-ignored [--json]
xfetch git ignore <path>... [--json] [--]
xfetch git large [--limit <N>] [--threshold <KiB>] [--json]
xfetch git binary [--limit <N>] [--json]
xfetch git worktrees [--json]
xfetch git submodules [--json]
xfetch git repo <owner/repo|url> [--json]
```

## status

```bash
xfetch git
xfetch git status
xfetch git status --short
xfetch git status --json
```

Shows repository, root, branch, commit and subject, status counts, upstream and
ahead/behind.

- `--short` prints one line: `repo@branch commit* upstream +ahead -behind`.
- `--json` returns `repo`, `root`, `branch`, `commit`, `subject`, `dirty`,
  `staged`, `modified`, `untracked`, `conflicted`, `upstream`, `ahead` and
  `behind`.
- Fails outside a Git repository.

## branch

```bash
xfetch git branch
xfetch git branch --json
```

Lists local branches with upstream, ahead/behind, merged, stale and last-commit
metadata. JSON keys: `current`, `default`, `count`, `branches[]` (`name`,
`current`, `default`, `upstream`, `ahead`, `behind`, `merged`, `stale`,
`last_commit_unix`).

## tags

```bash
xfetch git tags
xfetch git tags --json
```

Lists tags, the latest tag and commits since it. JSON keys: `count`, `latest`,
`commits_since_latest`, `tags[]` (`name`, `commit`, `created_unix`, `semver`).

## release

```bash
xfetch git release 0.2.0
xfetch git release 0.2.0 --json
```

Checks whether the worktree is clean and whether the release tag exists
(`v<version>` or `<version>`). JSON keys: `version`, `valid`, `clean`, `tag`
(the found tag name or `null`), `checks[]` (`check`, `status`, `detail`).
Exits `0` when clean and tagged, `2` otherwise.

## conflicts

```bash
xfetch git conflicts
xfetch git conflicts --json
```

Lists files with unresolved merge conflicts. JSON keys: `count`, `files[]`.

## since

```bash
xfetch git since
xfetch git since v0.1.0
xfetch git since main --json
```

Summarises commits, changed files and authors since a reference. The default
reference is the latest tag, then `HEAD~10` when that revision exists,
otherwise the root commit.

JSON keys: `from`, `range`, `commits`, `files_changed`, `authors[]`.

## stash

```bash
xfetch git stash
xfetch git stash --json
```

Lists stash entries without printing diffs. JSON keys: `count`, `entries[]`
(`ref`, `message`, `date`).

## changelog

```bash
xfetch git changelog
xfetch git changelog --since v0.1.0
xfetch git changelog --since v0.1.0 --json
```

Drafts a changelog from conventional commits, grouped by type. Without
`--since`, it uses the latest tag, then the full history. JSON keys: `from`,
`range`, `commits`, `groups` (`feat`, `fix`, `docs`, `style`, `refactor`,
`perf`, `test`, `build`, `ci`, `chore`, `revert`, `other`).

## diffstat

```bash
xfetch git diffstat
xfetch git diffstat v0.1.0
xfetch git diffstat v0.1.0 --limit 50 --json
```

Reports changed files, additions, deletions and binary counts since a reference
or the working tree. `--limit` caps the file list. JSON keys: `range`,
`files_changed`, `additions`, `deletions`, `binary`, `files[]` (`path`,
`additions`, `deletions`, `binary`).

## contributors

```bash
xfetch git contributors
xfetch git contributors --since v0.1.0
xfetch git contributors --since v0.1.0 --limit 10 --json
```

Lists top authors by commit count. JSON keys: `range`, `count`, `authors[]`
(`author`, `commits`).

## commit

```bash
xfetch git commit "feat: add git layer"
xfetch git commit "updated docs" --free
xfetch git commit "feat: add git layer" --json
```

Validates a commit message. By default it enforces Conventional Commits (type,
optional scope, description, length and no trailing period); `--free` only
checks the structural rules. Invalid messages exit `2`. JSON keys: `valid`,
`message`, `errors[]`.

## hooks

```bash
xfetch git hooks
xfetch git hooks --json
```

Lists Git hooks, their installation state and permissions, including
`core.hooksPath`. JSON keys: `hooks_dir`, `custom_hooks_path`, `installed`,
`available`, `hooks[]` (`name`, `installed`, `executable`, `sample`).

## tracked-ignored

```bash
xfetch git tracked-ignored
xfetch git tracked-ignored --json
```

Lists tracked files that also match `.gitignore`. JSON keys: `count`,
`files[]`.

## ignore

```bash
xfetch git ignore target/debug
xfetch git ignore src/generated --json
xfetch git ignore -- -leading-dash
```

Explains which `.gitignore` rule matches each path. Use `--` before paths that
start with a hyphen. JSON keys: `checked`, `ignored`, `entries[]` (`path`,
`ignored`, `rule`).

## large

```bash
xfetch git large
xfetch git large --limit 10 --threshold 256
xfetch git large --json
```

Lists the largest tracked files above a threshold. Defaults: `--limit 20`,
`--threshold 512` KiB. JSON keys: `tracked_files`, `threshold_bytes`,
`total_bytes`, `files[]` (`path`, `size_bytes`).

## binary

```bash
xfetch git binary
xfetch git binary --limit 10
xfetch git binary --json
```

Detects tracked binary files by extension and content sniffing. Default
`--limit 50`. JSON keys: `count`, `scanned`, `files[]` (`path`, `size_bytes`).

## worktrees

```bash
xfetch git worktrees
xfetch git worktrees --json
```

Lists worktrees, branches, commits and state. JSON keys: `count`,
`worktrees[]` (`path`, `head`, `branch`, `bare`, `detached`, `locked`,
`lock_reason`, `prunable`).

## submodules

```bash
xfetch git submodules
xfetch git submodules --json
```

Lists submodules, commits and initialization state, offline. JSON keys: `count`,
`submodules[]` (`path`, `commit`, `state`, `describe`).

## repo

```bash
xfetch git repo rust-lang/rust
xfetch git repo https://github.com/rust-lang/rust
xfetch git repo git@github.com:rust-lang/rust.git --json
xfetch git repo golang/go --no-logo
xfetch git repo python/cpython --glyphs
```

Shows GitHub repository metadata from the GitHub API with the block-art logo of
the predominant language next to the info. This is the only command that uses the
network; it sends one read-only HTTPS request to `api.github.com`. Set
`GH_TOKEN` or `GITHUB_TOKEN` to raise the API rate limit.

```text
       ▄▄█▄██▄█▄▄                     repo: rust-lang/rust
    ▄██████████████▄                  author: rust-lang
  ▄███▀▀   ▀▀   ▀▀███▄                languages: Rust, HTML, Shell, C, JavaSc...
 ▄███████████████▄ ███▄               stars: 122662
▄██▀█▀████▀▀▀▀████ █▀██▄              forks: 16550
▄██▀▀ ███████████▀ ▀▀██▄              watchers: 1578
▀██▄  ████▀▀▀████▄  ███▀              open issues: 12725
▀███████████  █████████▀              license: Apache-2.0
 ▀████▀▀▀▀▀▀  ▀▀▀▀████▀               updated: 2026-12-14T12:47:21Z
  ▀███▀█        █▀███▀                url: https://github.com/rust-lang/rust
    ▀██████▄▄██████▀                  description: Empowering everyone to bui...
       ▀▀█▀██▀█▀▀
```

Layout options:

- `--no-logo` (or `XFETCH_GIT_LOGO=off`) prints only the info column;
  `--logo` (default) shows the logo.
- `--glyphs` (or `XFETCH_GIT_GLYPHS=on`) prefixes each line with a Nerd Font
  glyph. It is on by default; use `--no-glyphs` (or
  `XFETCH_GIT_GLYPHS=off`) if your font lacks the glyphs.
- `--gap N` (or `XFETCH_GIT_GAP=N`) sets the extra gap after the logo; the
  default is 12, matching the core xfetch layout.
- `--width N` (or `XFETCH_GIT_WIDTH=N`) sets the width budget. Without it the
  command uses `COLUMNS` and falls back to 80. On narrow terminals the gap
  shrinks before the info is truncated.

The example omits the Nerd Font glyphs for readability; they are on by default.

The art uses Unicode half blocks (`█`, `▀`, `▄`) and is generated from each
language's official vector logo. It lives in
`src/features/git/remote/repo/logos/*.txt` and is compiled into the binary; it
adds no network requests. Unknown languages use a generic git graph.

JSON keys: `repo`, `author`, `languages[]`, `stars`, `forks`, `watchers`,
`open_issues`, `license`, `updated`, `url`, `description`.

## Defaults and limits

| Command | Default |
| --- | --- |
| `release` | Requires `<version>`; accepts `v<version>` or `<version>` tag |
| `since` | Latest tag, then `HEAD~10` when it exists, otherwise the root commit |
| `changelog` | Latest tag, then full history |
| `diffstat` | `HEAD` or the working tree |
| `contributors` | Top 20 authors |
| `large` | 20 files above 512 KiB |
| `binary` | 50 matches |
| `commit` | Conventional Commits (use `--free` for structure only) |

Output is bounded; long lists are capped. Validation errors exit `2`.

## JSON output

All commands emit one JSON object with stable keys. Example:

```json
{
  "repo": "xfetch-layers/git",
  "branch": "main",
  "commit": "abc1234",
  "dirty": false,
  "upstream": "origin/main",
  "ahead": 0,
  "behind": 0
}
```

Diagnostics go to stderr, so JSON stdout can be piped to `jq`.

## Related documents

- [Overview](01-overview.md)
- [Command contracts](03-command-contracts.md)
- [Layer structure](structure.md)
- [Troubleshooting](07-troubleshooting.md)
- [Feature reference](features/git.md)
