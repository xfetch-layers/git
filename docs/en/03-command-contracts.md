# Git command contracts

`git` is one feature: a vertical slice under `src/features/git/` implementing
the internal `Feature` trait (`name`, `summary`, `run`, `describe`) with a
`static FEATURE`. The layer runner in `layer.rs` handles the protocol and
delegates.

The feature is split by responsibility:

| Module | Responsibility |
| --- | --- |
| `context/` | Git runner, repository model, branch/status helpers |
| `state/` | `status`, `branch`, `tags`, `release`, `conflicts` |
| `history/` | `since`, `stash`, `changelog`, `diffstat`, `contributors` |
| `workflow/` | `commit`, `hooks` |
| `hygiene/` | `tracked-ignored`, `ignore`, `large`, `binary` |
| `workspace/` | `worktrees`, `submodules` |
| `remote/` | `repo` (read-only GitHub metadata) |

Detailed syntax and options are in [Usage](02-usage.md) and the full command
morphology is in the [git feature reference](features/git.md); the module layout
is in [Layer structure](structure.md).

## Common contract

Every command:

- runs `git` locally from the layer request working directory;
- accepts `-h`/`--help` and `--json`;
- prints results to stdout and diagnostics to stderr;
- returns exit code `2` for invalid arguments or validation errors;
- is read-only: no commits, hook installation, git fetches, checkouts, diffs or
  repository writes; every command is offline except `repo`, which performs a
  read-only GitHub API lookup;
- bounds subprocess output and caps long lists;
- emits `none` for missing text data and `null` in JSON.

## State contracts

- `status` requires a Git repository and fails outside one. It reports dirty
  counts, upstream and ahead/behind; `--short` is a one-line summary.
- `branch` lists local branches and computes ahead/behind only when an upstream
  exists. Missing upstream is `none`/`null`.
- `tags` reports tags, the latest tag and commits since it. Non-semver tags are
  still listed with `semver: false`.
- `release <version>` requires a Git repository and checks a clean worktree and
  the existence of tag `v<version>` or `<version>`. It reports `checks[]` with
  `ok`/`warn` and exits `2` when either check fails; it never creates tags.
- `conflicts` reports unresolved merge paths; an empty result is successful.

## History contracts

- `since` uses the latest tag, then `HEAD~10` when that revision exists,
  otherwise the root commit, unless a reference is supplied. An invalid
  reference is an error.
- `stash` lists entries without applying, dropping or printing diffs.
- `changelog` uses the latest tag, then the full history. It groups known
  conventional types and puts the rest under `other`.
- `diffstat` compares against `HEAD` or the working tree when no reference is
  given; binary entries are marked.
- `contributors` lists top authors, capped by `--limit` (default 20). It does
  not fetch mailmap or network data.

## Workflow contracts

- `commit <message>` validates the message only; it never creates a commit.
  Conventional Commits are enforced by default; `--free` checks structure only.
  Invalid messages exit `2`.
- `hooks` reports the hooks directory, custom `core.hooksPath`, installed and
  sample hooks, and executable state. It never installs or modifies hooks.

## Hygiene contracts

- `tracked-ignored` lists tracked files that match `.gitignore`; an empty list
  is successful.
- `ignore <path>...` explains the matching rule. Paths after `--` are literal.
- `large` lists tracked files above the threshold (default 512 KiB, limit 20).
- `binary` detects tracked binary files by extension and content sniffing
  (limit 50).
- None of these commands reads secrets or uploads file contents.

## Workspace contracts

- `worktrees` lists worktrees, branch/commit, bare/detached and lock/prunable
  state. It never creates, locks or removes worktrees.
- `submodules` reports submodule path, commit and initialization state
  (initialized, uninitialized, modified, conflict) offline. It never runs
  `submodule update`.

## Remote contract

- `repo <owner/repo|url>` accepts `owner/repo`, `https://github.com/owner/repo`
  and `git@github.com:owner/repo.git`.
- It performs one bounded, read-only request to `api.github.com/repos/{owner}/{repo}`
  plus an optional `/languages` request.
- It never writes the repository, never calls `git fetch` and never uploads
  repository contents.
- `GH_TOKEN` or `GITHUB_TOKEN` is optional and only raises the API rate limit.
- HTTP and JSON failures are command errors; a missing `/languages` response
  degrades to an empty language list.
- Text output renders the predominant language (the first `/languages` entry)
  from embedded half-block art in `remote/repo/logos/*.txt`. Unknown languages
  use a fallback logo and add no network requests.
- `--no-logo` hides the logo, `--glyphs` (default) prefixes Nerd Font glyphs,
  `--no-glyphs` disables them, `--gap N` sets the extra logo gap and `--width N`
  sets the layout budget. Equivalent
  `XFETCH_GIT_LOGO`, `XFETCH_GIT_GLYPHS`, `XFETCH_GIT_GAP` and
  `XFETCH_GIT_WIDTH` environment variables are supported. `--json` ignores all
  layout options.

## Error and exit semantics

- `0`: success, including empty result sets.
- `2`: usage/validation error, invalid reference, invalid limit, a commit
  message that fails validation, or a failed `release` readiness check.
- Fatal Git failures are returned as command errors with a diagnostic; the
  layer does not attempt recovery or repository writes.

## Boundaries

- `dev` owns project/build/review/version checks; `git` owns Git inspection
  including release cleanliness and tags.
- `security` owns hashing, signed reports, inventory and file metadata; `git`
  must not read secrets or report security metadata.
- Except for the explicit `repo` GitHub lookup, the layer never uses the
  network, so remote-tracking data is only what the local repository already
  contains.
