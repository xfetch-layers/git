# Changelog

## 0.2.0 - 11-12-2026

### Added

- `conflicts`: unresolved merge paths.
- `diffstat [ref]`: changed files, additions, deletions and binary counts,
  with `--limit`.
- `contributors`: top authors by commit count, with `--since` and `--limit`.
- `ignore <path>...`: explains which `.gitignore` rule matches a path.
- `worktrees`: worktrees, branch, commit and state.
- `submodules`: submodule commit and initialization state, offline.
- Unit tests for every new parser and output path.

### Changed

- Repository renamed from `xfetch-layers/github` to `xfetch-layers/git`.
  The layer name and command remain `git`.
- Split the git feature into one module per command plus `dispatch`,
  `metadata` and shared `classify` façades.
- Added GPL-3.0 `LICENSE` and `SECURITY.md` with `x@xscriptor.com`.
- CI now runs on pushes to `main` and pull requests to `main` or `dev`; added a
  manual `release.yml` that only runs on `main`.
- Version bumped to `0.2.0`.

## 0.1.0 - 11-12-2026

### Added

- Initial extraction of the git feature from the `dev` layer into the
  standalone `git` layer.
- Top-level command surface: `xfetch git` and the `status`, `branch`, `tags`,
  `since`, `stash`, `changelog`, `commit`, `hooks`, `tracked-ignored`, `large`
  and `binary` subcommands.
- JSON output for every command and `--short` for `status`.
- Bilingual structure documentation and a feature reference.
- Local CI via `scripts/ci.sh` and a GitHub Actions workflow.
