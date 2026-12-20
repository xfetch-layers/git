# Changelog

## Unreleased

### Fixed

- `since` without a reference now falls back from the latest tag to `HEAD~10`
  only when that revision exists, then to the root commit, so repositories
  with short history and no tags no longer fail with an invalid reference.
- `ignore` treats `git check-ignore` exit code `1` as an empty match list and
  reports `ignored: 0` with exit code `0` when no path is ignored.
- `ignore` disables git path quoting (`core.quotepath=false`) and normalizes
  Windows path separators before calling `git check-ignore`, so backslash
  paths and non-ASCII names match their rules on Windows.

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
- `repo <owner/repo|url>`: GitHub repository metadata (author, languages,
  stars, forks, watchers, open issues, license, last update, description),
  with `--json`. Native port of the `commands/github` wasm command. This is the
  only networked command in the layer: one read-only request to
  `api.github.com`, with optional `GH_TOKEN`/`GITHUB_TOKEN`.
- `repo` text layout: side-by-side block-art logo of the predominant language and
  the info column, with `--no-logo`, `--no-glyphs`, `--gap N`, `--width N` and
  matching `XFETCH_GIT_*` environment variables. Unknown languages use a
  fallback logo.
- Embedded half-block logos for 24 languages under `remote/repo/logos/`,
  generated from official vector art, plus
  `unicode-width` for correct truncation.
- `ureq` HTTP client, pinned to `3.5.2` to match the core toolchain.

### Changed


- `repo` now shows the logo and Nerd Font glyphs by default. Use `--no-logo`
  and `--no-glyphs` (or `XFETCH_GIT_LOGO=off` and `XFETCH_GIT_GLYPHS=off`) to
  turn them off.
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
