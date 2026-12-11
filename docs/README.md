# git layer documentation

`xfetch-layers/github` publishes the `git` layer for xfetch.

| Document | Audience |
| --- | --- |
| [Layer structure (English)](en/structure.md) | Maintainers and contributors |
| [Estructura de la capa (Español)](es/estructura.md) | Mantenedores y contribuyentes |
| [Feature reference](../src/features/git/README.md) | Users of `xfetch git` |

## Quick start

```bash
xfetch layer install git
xfetch git
xfetch git branch --json
```

The repository is named `github`; the layer command is `git`. The catalog route
maps the layer name to this repository, so the repository name does not have to
match the command.
