# Candidates and boundaries

[Structure index](../structure.md) · [Español](../../es/structure/05-candidates-and-boundaries.md)

## Candidate git utilities

The first batch is implemented: `conflicts`, `diffstat`, `contributors`,
`ignore`, `worktrees` and `submodules`. Remaining read-only additions that fit
this layer and do not overlap `dev` or `security`:

| Candidate | Command | Notes |
| --- | --- | --- |
| Activity | `xfetch git activity` | Commit counts per period from local history. |
| Hotspots | `xfetch git hotspots` | Most frequently changed files. |
| LFS | `xfetch git lfs` | LFS files and pointers, offline. |
| Shallow | `xfetch git shallow` | Shallow clone state. |
| Sparse checkout | `xfetch git sparse` | Sparse-checkout state. |

## Layer boundaries

- `git` inspects repository state, history and hygiene, including release
  cleanliness and tags. It does not build, test or audit the project and does
  not check project/version files; that belongs to the `dev` layer.
- The `security` layer owns inventory, hashing, signing, secrets, file metadata
  and SSH keys. This layer must not read secrets or report security metadata.
- The layer is read-only: it never commits, installs hooks, fetches remotes,
  checks out worktrees, prints diffs or modifies the repository.
- Every command is offline except `repo`, which performs a single bounded,
  read-only GitHub API lookup for repository metadata (plus an optional
  `/languages` request).
