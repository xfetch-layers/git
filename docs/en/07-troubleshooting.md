# Git troubleshooting

## `unknown command or layer 'git'`

The catalog route for this repository is not published yet. Install it
explicitly:

```bash
xfetch layer install git --repo https://github.com/xfetch-layers/git.git
xfetch layer list
```

For a local checkout:

```bash
xfetch layer install .
```

## `fatal: not a git repository`

`status` and other commands need a Git worktree. Run xfetch from inside the
repository or let the layer request `cwd` point at it. Commands that cannot run
outside a repository report an empty result instead of modifying anything.

## A global flag is not applied by the layer

Global flags must come before the layer name; command flags follow the command:

```bash
xfetch --json git branch     # global JSON output
xfetch git branch --json     # command JSON output
```

## `since` fails with an invalid reference

The default is the latest tag, then `HEAD~10`. Pass a valid ref:

```bash
xfetch git since v0.1.0
xfetch git since HEAD~5 --json
```

An invalid reference exits `2` with a diagnostic.

## `changelog` is empty or groups commits under `other`

Without `--since`, the command uses the latest tag and then the full history.
Only conventional types (`feat`, `fix`, `docs`, `style`, `refactor`, `perf`,
`test`, `build`, `ci`, `chore`, `revert`) get dedicated groups; the rest go to
`other`. If there are no commits in the range, the result is empty.

## `commit` rejects a valid message

By default Conventional Commits are enforced. Use a valid type/scope or disable
the extra rules with `--free`:

```bash
xfetch git commit "feat(git): add branch markers"
xfetch git commit "updated notes" --free
```

Invalid messages exit `2` and list the errors with `--json`.

## `hooks` shows no installed hooks

The command reports the repository's hooks directory and `core.hooksPath`. A
fresh repository normally only has `.sample` files; they are shown as
`sample`, not installed. The layer never installs hooks.

## `tracked-ignored` or `ignore` returns nothing

`tracked-ignored` lists files that are tracked *and* match `.gitignore`.
`ignore` explains a path's matching rule; use `--` for paths that start with a
hyphen:

```bash
xfetch git ignore -- -generated/file
```

An empty result is successful.

## `large` or `binary` misses files

`large` defaults to 20 files above 512 KiB; change the threshold or limit:

```bash
xfetch git large --threshold 64 --limit 100
xfetch git binary --limit 100
```

`binary` uses extension and content sniffing; a file may be intentionally
listed or omitted based on those heuristics.

## Worktrees and submodules look incomplete

Both commands are offline and read-only. `worktrees` reports lock/prunable and
detached state without changing it; `submodules` reports initialized,
uninitialized, modified or conflict state without running `submodule update`.
Run the corresponding Git command yourself if you need to repair the checkout.

## JSON fields are `null` or text says `none`

Missing upstream or unavailable data is `null` in JSON and `none` in text. This
is not an error. Check the repository state and upstream configuration.

## Output is capped

Long lists are intentionally bounded. Increase the command limit where it
exists (`large`, `binary`, `diffstat`, `contributors`) or narrow the range with
`since`/`changelog`.

## A catalog install uses old code

Catalogs build committed repository content. Commit and push, or test the
working tree with:

```bash
xfetch layer install .
```

`XFETCH_LAYER_REPO` and `XFETCH_LAYER_INDEX` can point at a fork or local
catalog for testing.

## Windows and paths

Git must be on `PATH`, and paths with spaces should be quoted. The layer returns
native paths and does not rewrite them. For commands with paths starting with a
hyphen, use `--` before the path list.

## Logs and diagnostics

Run with core diagnostics before the layer name:

```bash
xfetch --log-level debug git status
xfetch --verbose git branch --json
```

Capture stderr separately when reporting a bug. Do not include secrets or
private repository data in issues.

## Related documents

- [Usage](02-usage.md)
- [Command contracts](03-command-contracts.md)
- [Testing](05-testing.md)
- [Release](06-release.md)
