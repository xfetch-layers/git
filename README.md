# xfetch git layer

[![CI](https://github.com/xfetch-layers/git/actions/workflows/ci.yml/badge.svg?branch=main&event=push)](https://github.com/xfetch-layers/git/actions/workflows/ci.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Git repository state, history and hygiene for xfetch, packaged as one
installable layer. The layer is published from the `xfetch-layers/git`
repository under the top-level command `git`.

```bash
xfetch layer install git
xfetch git --short
xfetch git status --json
xfetch git release 0.2.0
xfetch git repo rust-lang/rust
```

## Features

| Command | Documentation | Description |
| --- | --- | --- |
| `xfetch git [command] [--json]` | [git](docs/en/features/git.md) | Repository state, history and hygiene |

Each command owns its help:

```bash
xfetch git --help
xfetch git status --help
xfetch git release --help
```

## Documentation

- [Documentation index](docs/README.md)
- [Layer structure (English)](docs/en/structure.md)
- [Estructura de la capa (Español)](docs/es/estructura.md)
- Feature references (English): [git](docs/en/features/git.md)
- Referencias de features (Español): [git](docs/es/features/git.md)

## Safety

The layer is read-only. Every command is offline except `xfetch git repo`,
which makes a single read-only HTTPS request to `api.github.com`. It never
modifies the repository, installs hooks, fetches git remotes or prints diffs.
Output is bounded and long lists are capped.
