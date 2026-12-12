# Security policy

## Reporting a vulnerability

Contact the maintainer privately at <x@xscriptor.com>. Include the affected
version, platform, impact and relevant diagnostics. Remove credentials, tokens,
private paths and repository contents that are not required to reproduce the
issue.

Do not open a public issue for an unpatched vulnerability.

## Supported versions

Maintainers investigate reports against the latest published release and the
current `dev` branch. Builds from development branches are intended for review
and testing.

## Trust boundaries

The `git` layer is a native executable with the invoking user's permissions. It
is not sandboxed. It runs local `git` commands from the request working
directory and reads repository metadata, tracked files and ignore rules.

The layer is read-only and offline: it does not create commits, install hooks,
fetch remotes, modify worktrees or print diffs. It does not read secrets or
upload file contents. Treat installation of the binary as running code with your
account's permissions and install only from trusted sources.
