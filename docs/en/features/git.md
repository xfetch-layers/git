# git feature

[Español](../../es/features/git.md)

Repository state, history and hygiene for the current project. The layer exposes
one feature slice under `src/features/git/` with all commands under
`xfetch git`.

## Command morphology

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
xfetch git commit <message>... [--free] [--json]
xfetch git hooks [--json]
xfetch git tracked-ignored [--json]
xfetch git ignore [--json] [--] <path>...
xfetch git large [--limit <N>] [--threshold <KiB>] [--json]
xfetch git binary [--limit <N>] [--json]
xfetch git worktrees [--json]
xfetch git submodules [--json]
xfetch git repo <owner/repo|url> [--json] [--logo|--no-logo] [--glyphs|--no-glyphs] [--gap <N>] [--width <N>]
```

Dispatch:

- No subcommand runs `status`.
- When the first argument starts with `-`, it is forwarded to `status`, so
  `xfetch git --json` and `xfetch git --short` work.
- `xfetch git --help` (or `-h`, `help`) prints feature help.
- `xfetch git <command> --help` prints command help.
- Every command accepts `--json` and `-h`/`--help`.
- Commands that accept numeric options also accept their `--flag=value` form
  where documented below (`--since=`, `--limit=`, `--threshold=`, `--gap=`,
  `--width=`).
- Unknown options, extra positions and invalid numbers exit `2`.

## Common behavior

- `git` runs locally from the layer request working directory (`cwd`).
- Every command is read-only: no commits, hooks installation, fetches,
  checkouts, diffs printed or repository writes.
- Every command is offline except `repo`, which performs read-only GitHub API
  requests.
- Results go to stdout; diagnostics go to stderr.
- Exit code `0` is success (including empty result sets); `2` is invalid usage
  or validation failure.
- Missing upstream or unavailable data is `none` in text and `null` in JSON.
- Output is bounded; long lists are capped as documented per command.

## `status`

```text
xfetch git [status] [--json|--short]
```

Shows repository context for the current working tree.

| Option | Behavior |
| --- | --- |
| `--short` | One-line summary: `repo@branch commit* upstream +ahead -behind`; `*` marks a dirty tree and the upstream part is omitted when there is none |
| `--json` | JSON object |
| `-h`, `--help` | Command help |

Behavior: resolves the repo root with `git rev-parse --show-toplevel`, repo
name from the root directory, branch from `git rev-parse --abbrev-ref HEAD`
(fallback `HEAD`), last commit and subject from `git log -1`, status counts from
`git status --porcelain=v1`, upstream from `git rev-parse --abbrev-ref
--symbolic-full-name @{u}` and ahead/behind from `git rev-list --left-right
--count HEAD...<upstream>`. Missing upstream gives `upstream: null`, `ahead: 0`,
`behind: 0`. Fails with exit `2` outside a Git repository.

Text output:

```text
repo: xfetch-layers/git
root: /path/to/git
branch: dev
commit: 1a2b3c4 subject line
status: clean
upstream: origin/dev (ahead 0, behind 0)
```

Dirty text format: `dirty (staged N, modified N, untracked N, conflicts N)`.
`upstream` prints `none` when absent.

JSON keys: `repo`, `root`, `branch`, `commit`, `subject`, `dirty`, `staged`,
`modified`, `untracked`, `conflicted`, `upstream`, `ahead`, `behind`.

```json
{
  "repo": "git",
  "root": "/path/to/git",
  "branch": "dev",
  "commit": "1a2b3c4",
  "subject": "subject line",
  "dirty": false,
  "staged": 0,
  "modified": 0,
  "untracked": 0,
  "conflicted": 0,
  "upstream": "origin/dev",
  "ahead": 0,
  "behind": 0
}
```

## `branch`

```text
xfetch git branch [--json]
```

Lists local branches with upstream, ahead/behind, merged and stale markers.

Options: `--json`, `-h`/`--help`. Requires a Git repository. Up to 200 local
branches are listed from `refs/heads`. The default branch comes from
`refs/remotes/origin/HEAD`, then `main`, then `master`, then the current branch.
`merged` is computed against the default branch. `stale` is true for branches
that are neither default nor current and whose last commit is older than 30
days. `upstream` is `null` when missing. Ahead/behind are computed only when an
upstream exists.

Text output prints `current:`, `default:` and rows with
`name marker +ahead -behind`; markers are `*` current, `m` merged, `s` stale.
No local branches prints `no local branches`.

JSON keys: `current`, `default`, `count`, `branches[]` (`name`, `current`,
`default`, `upstream`, `ahead`, `behind`, `merged`, `stale`,
`last_commit_unix`).

```json
{
  "current": "dev",
  "default": "main",
  "count": 1,
  "branches": [
    {
      "name": "dev",
      "current": true,
      "default": false,
      "upstream": "origin/dev",
      "ahead": 1,
      "behind": 0,
      "merged": false,
      "stale": false,
      "last_commit_unix": 1790000000
    }
  ]
}
```

## `tags`

```text
xfetch git tags [--json]
```

Lists tags sorted by newest creator date (up to 500), the latest tag and the
commits since it. Requires a Git repository. `semver` marks tags accepted by
the layer semver check. `commits_since_latest` counts `<latest>..HEAD`, or
`HEAD` when there are no tags; it is `null` when it cannot be computed.

Text output: `no tags` when empty, otherwise `tags:`, `latest:`, `commits since
latest:` and rows with tag name and `semver`/`other`.

JSON keys: `count`, `latest`, `commits_since_latest`, `tags[]` (`name`,
`commit`, `created_unix`, `semver`).

```json
{
  "count": 1,
  "latest": "v0.2.0",
  "commits_since_latest": 0,
  "tags": [
    { "name": "v0.2.0", "commit": "1a2b3c4", "created_unix": 1790000000, "semver": true }
  ]
}
```

## `release`

```text
xfetch git release <version> [--json]
```

Checks Git release readiness for one version. Requires exactly one non-empty
version argument; missing/empty version, extra versions or unknown flags exit
`2`. Requires a Git repository.

Checks:

- `git clean`: `git status --porcelain` is empty (`ok` / `clean`) or has output
  (`warn` / `uncommitted changes`);
- `git tag`: tag `v<version>` or `<version>` exists (`ok` / `tag exists`) or
  neither exists (`warn` / `tag missing`). The first existing tag is reported
  in `tag`; otherwise `null`.

`valid` is true only when both checks pass. Exits `0` when valid, `2` otherwise.
The command never creates tags or modifies the repository.

Text output:

```text
version: 0.2.0
valid: yes

[ok] git clean  clean
[ok] git tag    tag exists
```

JSON keys: `version`, `valid`, `clean`, `tag`, `checks[]` (`check`, `status`,
`detail`).

```json
{
  "version": "0.2.0",
  "valid": true,
  "clean": true,
  "tag": "v0.2.0",
  "checks": [
    { "check": "git clean", "status": "ok", "detail": "clean" },
    { "check": "git tag", "status": "ok", "detail": "tag exists" }
  ]
}
```

## `conflicts`

```text
xfetch git conflicts [--json]
```

Lists files with unresolved merge conflicts using `git diff --name-only
--diff-filter=U -z`, capped at 500 paths. Requires a Git repository. An empty
result is successful.

Text output: `no conflicts` or `conflicts: N` followed by one path per line.

JSON keys: `count`, `files[]`.

## `since`

```text
xfetch git since [<ref>] [--json]
```

Summarises commits, changed files and authors since a reference. Options:
`--json`, `-h`/`--help`; at most one positional reference. Requires a Git
repository. Default reference is the latest tag, then `HEAD~10` when that
revision exists, otherwise the root commit. Range is
`<ref>..HEAD`. An invalid reference exits `2`. `commits` comes from `git
rev-list --count`, `files_changed` counts `git diff --name-only`, and `authors`
lists up to 20 entries from `git shortlog -sn`.

Text output: `range:`, `commits:`, `files changed:` and either `authors: none`
or an `authors:` list with commit count and author name.

JSON keys: `from`, `range`, `commits`, `files_changed`, `authors[]` (`commits`,
`author`).

## `stash`

```text
xfetch git stash [--json]
```

Lists stash entries without printing diffs using `git stash list`. Requires a
Git repository. Each entry has ref (`stash@{n}`), message and relative date. An
empty result or unavailable stash list is successful.

Text output: `no stashes` or `stashes: N` followed by `ref  message  (date)`
rows.

JSON keys: `count`, `entries[]` (`ref`, `message`, `date`).

## `changelog`

```text
xfetch git changelog [--since <ref>] [--json]
```

Drafts a changelog from conventional commits. Options: `--since <ref>`,
`--since=<ref>`, `--json`, `-h`/`--help`. A bare positional reference is also
accepted as the since reference. Requires a Git repository. Without a
reference, the latest tag is used; if no tag exists the full history is used
(range `HEAD`). At most 500 commits are read from `git log <range> -n 500`.
Commits are grouped by subject type: `feat`, `fix`, `docs`, `style`, `refactor`,
`perf`, `test`, `build`, `ci`, `chore`, `revert`, plus `other` for everything
else.

Text output starts with `# Changelog draft`, a `Range:` line with total
commits, and one Markdown section per non-empty group with bullets
`- subject (author, hash)`. With no commits it reports `No commits in range.`.

JSON keys: `from` (reference or `null`), `range`, `commits`, `groups` (object
keyed by commit type; each array entry has `hash`, `subject`, `author`).

```json
{
  "from": "v0.2.0",
  "range": "v0.2.0..HEAD",
  "commits": 2,
  "groups": {
    "feat": [
      { "hash": "1a2b3c4", "subject": "feat(git): add release", "author": "Dev" }
    ]
  }
}
```

## `diffstat`

```text
xfetch git diffstat [<ref>] [--limit <N>] [--json]
```

Summarises changed files and lines. Options: `--limit <N>` or `--limit=N`
(default `20`, clamped to `1..=500`), `--json`, `-h`/`--help`, and at most one
positional reference. Requires a Git repository.

With a reference, the diff range is `<ref>..HEAD`. Without one, it compares the
working tree against `HEAD` (`working tree vs HEAD`), or against the empty tree
when `HEAD` does not exist (`working tree`). Uses `git diff --numstat
--no-renames -z`, caps parsed records at 5,000 and sorts files by total changed
lines descending, then shows the first `--limit` files. Binary entries have
`additions`/`deletions: null` and `binary: true`. Invalid limits or references
exit `2`.

Text output prints `range:`, `files changed:`, `additions:`, `deletions:`,
`binary:` and either `no changed files` or rows with additions, deletions and
path (or `binary` for binary files).

JSON keys: `range`, `files_changed`, `additions`, `deletions`, `binary`,
`files[]` (`path`, `additions`, `deletions`, `binary`).

## `contributors`

```text
xfetch git contributors [--since <ref>] [--limit <N>] [--json]
```

Lists top authors by commit count. Options: `--since <ref>` or `--since=<ref>`,
`--limit <N>` or `--limit=N` (default `20`, clamped to `1..=500`), `--json`,
`-h`/`--help`. No positional arguments are accepted. Requires a Git repository.
The range is `<ref>..HEAD` when `--since` is given, otherwise `HEAD` (all
reachable history). Uses `git shortlog -sn` and caps authors with `--limit`.

Text output: `range:`, `authors:` count and rows `commits  author`.

JSON keys: `range`, `count`, `authors[]` (`commits`, `author`).

## `commit`

```text
xfetch git commit <message>... [--free] [--json]
```

Validates a commit message without creating a commit. Positional words are
joined with single spaces into the message; at least one message word is
required. Options: `--free`, `--json`, `-h`/`--help`. Options starting with `-`
are rejected as unknown unless they are one of the supported flags.

Validation rules: the subject (first line, trimmed) must be non-empty, at most
72 characters and must not end with a period. By default Conventional Commits
are enforced too: `type(scope): description` (scope optional), known type among
`feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`,
`chore`, `revert`, non-empty description, scope non-empty and lowercase
alphanumeric plus `-`, `_`, `.`, balanced parentheses. `--free` checks only the
structural rules (subject present, length and trailing period). Invalid
messages and missing messages exit `2`.

Text output: `valid: <subject>` or `invalid commit message` followed by
`- <error>` lines.

JSON keys: `valid`, `message` (first line), `errors[]`.

## `hooks`

```text
xfetch git hooks [--json]
```

Lists Git hooks, installation state and permissions. Requires a Git repository.
The hooks directory comes from `git rev-parse --git-path hooks`, resolved
against the request working directory; `core.hooksPath` is read when set. It
checks the standard hook names (`applypatch-msg`, `pre-applypatch`,
`post-applypatch`, `pre-commit`, `pre-merge-commit`, `prepare-commit-msg`,
`commit-msg`, `post-commit`, `pre-rebase`, `post-checkout`, `post-merge`,
`pre-push`, `pre-receive`, `update`, `proc-receive`, `post-receive`,
`post-update`, `reference-transaction`, `push-to-checkout`, `pre-auto-gc`,
`post-rewrite`, `sendemail-validate`, `fsmonitor-watchman`,
`post-index-change`). For each hook: `installed` (file exists), `executable`
(any execute bit on Unix; true for existing files on non-Unix) and `sample`
(`<name>.sample` exists). Never installs or modifies hooks.

Text output: `hooks dir:`, `installed: N/24`, optional `core.hooksPath:` and
one status row per hook (`installed`, `not executable`, `sample only`,
`missing`).

JSON keys: `hooks_dir`, `custom_hooks_path`, `installed`, `available`, `hooks[]`
(`name`, `installed`, `executable`, `sample`).

## `tracked-ignored`

```text
xfetch git tracked-ignored [--json]
```

Lists tracked files that also match `.gitignore` using `git ls-files -ci
--exclude-standard`, capped at 500 files. Requires a Git repository. An empty
result is successful.

Text output: `no tracked files match .gitignore` or `tracked but ignored: N`
followed by one path per line.

JSON keys: `count`, `files[]`.

## `ignore`

```text
xfetch git ignore <path>... [--json] [--]
```

Explains which `.gitignore` rule matches each path using `git check-ignore -v
--non-matching -- <paths>`. Requires a Git repository and at least one path;
more than 100 paths is a usage error. Use `--` to stop option parsing so paths
starting with `-` are treated literally. Options must appear before `--`;
`--json` and `-h`/`--help` are accepted.

Each entry reports `ignored` and the matching `rule` (or `null` when not
ignored). Text output prints `checked: N  ignored: M` and per path
`path  ignored by rule` or `path  not ignored`. The command still succeeds
with `ignored: 0` when no path matches a rule; `git check-ignore` exit code `1`
is treated as an empty match list.

JSON keys: `checked`, `ignored`, `entries[]` (`path`, `ignored`, `rule`).

## `large`

```text
xfetch git large [--limit <N>] [--threshold <KiB>] [--json]
```

Lists the largest tracked files at or above a threshold. Options: `--limit
<N>` or `--limit=N` (default `20`), `--threshold <KiB>` or `--threshold=<KiB>`
(default `512`), `--json`, `-h`/`--help`. Invalid numbers or unknown arguments
exit `2`. Requires a Git repository.

Tracked files come from `git ls-files -z` (up to 20,000 paths). Each existing
file's size is read; `total_bytes` sums all tracked sizes, files with size >=
`threshold * 1024` are matched, sorted by size descending and truncated to
`--limit`. `threshold_bytes` is `threshold * 1024`.

Text output: `no tracked files at or above N KiB (tracked, total)` or a header
with threshold/tracked/total and rows of human-readable size and path.

JSON keys: `tracked_files`, `threshold_bytes`, `total_bytes`, `files[]`
(`path`, `size_bytes`).

## `binary`

```text
xfetch git binary [--limit <N>] [--json]
```

Detects tracked binary files by extension and content sniffing. Options:
`--limit <N>` or `--limit=N` (default `50`), `--json`, `-h`/`--help`. Invalid
limits or unknown arguments exit `2`. Requires a Git repository.

Scans up to 5,000 tracked files from `git ls-files -z`. A file is binary when
its extension is one of `png`, `jpg`, `jpeg`, `gif`, `pdf`, `zip`, `gz`, `xz`,
`zst`, `bz2`, `7z`, `exe`, `dll`, `so`, `dylib`, `wasm`, `class`, `jar`, `ico`,
`woff`, `woff2`, `ttf`, `otf`, `mp3`, `mp4`, `mov`, `webm`, or when the first
8,192 bytes contain a NUL byte. Stops once `--limit` matches are collected.
`scanned` is the number of tracked files considered (capped at 5,000).

Text output: `no tracked binary files found` or `tracked binary files: N`
followed by rows of human-readable size and path.

JSON keys: `count`, `scanned`, `files[]` (`path`, `size_bytes`).

## `worktrees`

```text
xfetch git worktrees [--json]
```

Lists worktrees, branches, commits and state from `git worktree list
--porcelain -z`, capped at 100 entries. Requires a Git repository. Fields:
`path`, full `head`, `branch` (with `refs/heads/` stripped, `null` when
detached), `bare`, `detached`, `locked`, `lock_reason`, `prunable`. It never
creates, locks or removes worktrees.

Text output: `no worktrees` or `worktrees: N` followed by rows with path,
branch (or `detached`), short head and optional markers `[bare, locked,
prunable]`.

JSON keys: `count`, `worktrees[]` (`path`, `head`, `branch`, `bare`,
`detached`, `locked`, `lock_reason`, `prunable`).

## `submodules`

```text
xfetch git submodules [--json]
```

Lists submodules, commits and initialization state offline using `git submodule
status`, capped at 500 entries. Requires a Git repository. The first status
character maps to `state`: space = `initialized`, `-` = `uninitialized`, `+` =
`modified`, `U` = `conflict`, anything else = `unknown`. `commit` is the
submodule commit; `describe` is the optional trailing `(description)`. It never
runs `submodule update`.

Text output: `no submodules` or `submodules: N` followed by rows with path,
state, short commit and optional `(describe)`.

JSON keys: `count`, `submodules[]` (`path`, `commit`, `state`, `describe`).

## `repo`

```text
xfetch git repo <owner/repo|url> [options]
```

Shows GitHub repository metadata with the block-art logo of the predominant
language next to the info. This is the only networked command: it sends a
read-only HTTPS request to `api.github.com` for repository metadata and an
optional `/languages` request. Requires exactly one source positional and no
other positional arguments.

Accepted sources: `owner/repo`, `https://github.com/owner/repo`,
`http://github.com/owner/repo`, `git@github.com:owner/repo.git` (an optional
trailing `.git` is stripped). Owner and repository must be non-empty, not `.`
or `..`, must not start with `-` and may contain only ASCII letters, digits,
`.`, `_` and `-`.

Options:

| Option | Default | Behavior |
| --- | --- | --- |
| `--json` | off | Print the metadata JSON object; layout flags and logo/glyph options are ignored |
| `--logo` / `--no-logo` | logo on | Show or hide the language block-art column |
| `--glyphs` / `--no-glyphs` | glyphs on | Prefix info lines with Nerd Font glyphs |
| `--gap N`, `--gap=N` | `12` | Extra gap after the logo; capped at `40` |
| `--width N`, `--width=N` | `COLUMNS` or `80` | Layout width budget; clamped to `40..=400` |
| `-h`, `--help` | | Print help |

Environment variables are used when the corresponding flag is absent:
`XFETCH_GIT_LOGO` and `XFETCH_GIT_GLYPHS` accept `1`/`true`/`on`/`yes` or
`0`/`false`/`off`/`no` (case-insensitive); `XFETCH_GIT_GAP` and
`XFETCH_GIT_WIDTH` are integers. Flags override environment variables. Without
a width flag or env value, `COLUMNS` is used and then `80`. On narrow terminals
the gap shrinks before info is truncated; info has a minimum width of 12
columns and long values end with `...`.

HTTP behavior: 5-second timeout, up to 5 redirects, maximum response body
256 KiB, `Accept: application/vnd.github+json` and API version header. Optional
`GH_TOKEN` (or `GITHUB_TOKEN`) is sent as a Bearer token to raise the rate
limit. HTTP failures are command errors; HTTP 403 suggests setting a token.
A failed `/languages` request degrades to an empty language list. Missing
fields use `unknown` for text fields, `none` for license/description and `0`
for numbers. Languages are sorted by byte count descending, then name.

Text output: optional block-art logo using the predominant language (embedded
in `src/features/git/remote/repo/logos/*.txt`; unknown languages use a fallback
logo and add no requests), plus info lines for `repo`, `author`, `languages`,
`stars`, `forks`, `watchers`, `open issues`, `license`, `updated`, `url` and
`description`. `--json` ignores logo/glyphs/gap/width.

JSON keys: `repo`, `author`, `languages[]`, `stars`, `forks`, `watchers`,
`open_issues`, `license`, `updated`, `url`, `description`.

```json
{
  "repo": "rust-lang/rust",
  "author": "rust-lang",
  "languages": ["Rust", "HTML", "Shell"],
  "stars": 122662,
  "forks": 16550,
  "watchers": 1578,
  "open_issues": 12725,
  "license": "Apache-2.0",
  "updated": "2026-12-14T12:47:21Z",
  "url": "https://github.com/rust-lang/rust",
  "description": "Empowering everyone to build reliable and efficient software."
}
```

## Defaults and limits

| Command | Default or cap |
| --- | --- |
| `branch` | Up to 200 local branches; stale after 30 days |
| `tags` | Up to 500 tags |
| `conflicts` | Up to 500 paths |
| `since` | Reference: latest tag, then `HEAD~10` when it exists, otherwise the root commit; authors capped at 20 |
| `stash` | All reported entries (bounded output) |
| `changelog` | Reference: latest tag, then full history; up to 500 commits |
| `diffstat` | `--limit 20` (clamped `1..=500`); up to 5,000 parsed records |
| `contributors` | `--limit 20` (clamped `1..=500`) |
| `commit` | Subject max 72 characters; no trailing period |
| `hooks` | 24 standard hook names |
| `tracked-ignored` | Up to 500 files |
| `ignore` | 1..=100 paths |
| `large` | `--limit 20`, `--threshold 512` KiB; up to 20,000 tracked files |
| `binary` | `--limit 50`; up to 5,000 scanned files; first 8,192 bytes sniffed |
| `worktrees` | Up to 100 worktrees |
| `submodules` | Up to 500 submodules |
| `repo` | 5 s timeout, 5 redirects, 256 KiB body; gap max 40; width 40..=400 |

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Command contracts](../03-command-contracts.md)
- [Layer structure](../structure.md)
- [git in Spanish](../../es/features/git.md)
