# git layer documentation

`xfetch-layers/git` publishes the `git` layer for xfetch.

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

The repository, layer and top-level command are all named `git`; the catalog
route points at `xfetch-layers/git`.
