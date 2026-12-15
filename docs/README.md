# git layer documentation

`xfetch-layers/git` publishes one installable layer with the top-level command
`xfetch git`.

## English

- [01 Overview](en/01-overview.md)
- [02 Usage](en/02-usage.md)
- [03 Command contracts](en/03-command-contracts.md)
- [04 Development](en/04-development.md)
- [05 Testing](en/05-testing.md)
- [06 Release](en/06-release.md)
- [07 Troubleshooting](en/07-troubleshooting.md)
- [Layer structure](en/structure.md)

## Español

- [01 Visión general](es/01-vision-general.md)
- [02 Uso](es/02-uso.md)
- [03 Contratos de comandos](es/03-contratos-de-comandos.md)
- [04 Desarrollo](es/04-desarrollo.md)
- [05 Pruebas](es/05-pruebas.md)
- [06 Publicación](es/06-publicacion.md)
- [07 Solución de problemas](es/07-solucion-de-problemas.md)
- [Estructura de la capa](es/estructura.md)

## Quick start

```bash
xfetch layer install git
xfetch git
xfetch git branch --json
```

The repository, layer and top-level command are all named `git`. The layer is
published through the `git` route (`priority 20`) in
`xfetch-layers/catalog`, so install by name.

## Feature references

Full command morphology, options, outputs and JSON contracts for the `git`
feature live under `en/features/` and `es/features/`.

| Feature | English | Español |
| --- | --- | --- |
| `git` | [en/features/git.md](en/features/git.md) | [es/features/git.md](es/features/git.md) |
