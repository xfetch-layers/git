# git feature

Repository state, history and hygiene for the current project.

```bash
xfetch git [status] [--json|--short]
```

## Commands

| Command | Description |
| --- | --- |
| `git` / `git status` | Repository, branch, commit, status and upstream |
| `git branch` | Local branches with upstream, ahead/behind and markers |
| `git tags` | Tags, latest tag and commits since it |
| `git conflicts` | Files with unresolved merge conflicts |
| `git since [ref]` | Commits, files and authors since a reference |
| `git stash` | Stash entries |
| `git changelog` | Draft a changelog from conventional commits |
| `git diffstat [ref]` | Changed files and lines since a ref or the working tree |
| `git contributors` | Top authors by commit count |
| `git commit <msg>` | Validate a commit message |
| `git hooks` | Git hooks and their state |
| `git tracked-ignored` | Tracked files that match `.gitignore` |
| `git ignore <path>` | Explain which `.gitignore` rule matches a path |
| `git large` | Largest tracked files |
| `git binary` | Tracked binary files |
| `git worktrees` | Worktrees, branches and state |
| `git submodules` | Submodules and their state |
| `git repo <owner/repo>` | GitHub repository metadata with the predominant-language block-art logo |

Every command accepts `--json`. `status` also accepts `--short`; `large`
accepts `--limit`/`--threshold`; `binary`, `diffstat` and `contributors` accept
`--limit`; `since`, `changelog`, `diffstat` and `contributors` accept a
reference; and `commit` accepts `--free`. `repo` shows the logo and Nerd Font
glyphs by default and accepts `--no-logo`, `--no-glyphs`, `--gap N` and
`--width N`.

## Examples

```bash
xfetch git
xfetch git --short
xfetch git branch --json
xfetch git changelog --since v0.1.0
xfetch git commit "feat(git): add tags command"
xfetch git large --limit 10 --threshold 256
xfetch git conflicts
xfetch git diffstat v0.1.0 --limit 10
xfetch git contributors --since v0.1.0
xfetch git ignore target/debug
xfetch git worktrees
xfetch git submodules
xfetch git repo rust-lang/rust
xfetch git repo https://github.com/rust-lang/rust --json
xfetch git repo golang/go --no-logo
xfetch git repo python/cpython --glyphs
```

## Behavior

- The feature runs `git` from the layer request working directory.
- `status` fails when the directory is not inside a git repository; commands
  that cannot run report an empty result instead.
- It does not modify the repository or install hooks. Only `repo` uses the
  network, through a single read-only GitHub API request.
- `repo` renders the predominant language from embedded block art in
  `remote/repo/logos/*.txt`. Logo and glyphs are on by default; gap and width
  are controlled by flags or `XFETCH_GIT_*` environment variables. No images or
  extra requests.
- Missing upstream information is reported as `none` in text and `null` in JSON.
- Output is bounded; long lists are capped and large diffs are never printed.

Run `xfetch git <command> --help` for exact options.
