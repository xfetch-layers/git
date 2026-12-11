# Changelog

## 11-12-2026

### Added

- Initial extraction of the git feature from the `dev` layer (`0.2.0`) into the
  standalone `git` layer published from `xfetch-layers/github`.
- Top-level command surface: `xfetch git` and the `status`, `branch`, `tags`,
  `since`, `stash`, `changelog`, `commit`, `hooks`, `tracked-ignored`, `large`
  and `binary` subcommands.
- JSON output for every command and `--short` for `status`.
- Bilingual structure documentation and a feature reference.
- Local CI via `scripts/ci.sh` and a GitHub Actions workflow.
