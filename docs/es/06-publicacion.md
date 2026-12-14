# Publicación de git

La capa `git` es una capa nativa distribuida desde
`github.com/xfetch-layers/git` mediante la ruta `git` (`priority 20`) en
`xfetch-layers/catalog`. Los usuarios la instalan por nombre.

## Fuentes de versión

La versión de la capa debe coincidir en:

- `Cargo.toml` (`package.version`)
- `xfetch-layer.json` (`version`)
- `index.json` (`entries[0].version`)

`index.json` se genera desde `xfetch-layer.json` con
`scripts/generate_catalog.py`. Su `catalog_version` es la versión del documento
de catálogo (actualmente `0.1.0`); súbela deliberadamente en el generador cuando
cambie el formato del catálogo o el tren de release.

La versión actual de la capa es **0.2.0**. El changelog registra 0.1.0 y 0.2.0.

## Checklist de release

1. Sube `version` en `Cargo.toml` y `xfetch-layer.json`.
2. Regenera el catálogo:

   ```bash
   python3 scripts/generate_catalog.py
   ```

3. Actualiza `CHANGELOG.md` con la fecha y los cambios.
4. Ejecuta las comprobaciones locales:

   ```bash
   bash scripts/ci.sh
   ```

5. Commitea los cambios de versión, changelog e índice en `dev`.
6. Crea y sube el tag (`vX.Y.Z`) en `main` y publica el release.
   `release.yml` es manual (`workflow_dispatch`) y solo corre en `main`;
   valida el tag contra `Cargo.toml`, `xfetch-layer.json` e `index.json`, y
   luego sube artefactos `tar.gz` con sumas `sha256` para Linux, macOS y
   Windows.
7. Verifica que la ruta resuelve desde `xfetch-layers/catalog`:

   ```bash
   xfetch layer install git
   ```

## Alcance de CI

- `push` solo corre en `main`.
- `pull_request` corre en `main` y `dev`.
- `workflow_dispatch` permite ejecuciones manuales.
- Dependabot apunta a `dev` semanalmente para Cargo y GitHub Actions.

## Reglas de versionado

- Usa versiones semánticas: `major.minor.patch` con sufijos opcionales de
  pre-release/build.
- Un comando nuevo o un cambio de comportamiento sube la minor; los arreglos
  suben la patch.
- Mantén `sdk_version` (`0.3.3`) y `min_xfetch_version` (`1.0.5`) correctos en
  el manifiesto y en la entrada de catálogo.
- No crees una entrada de catálogo por comando. Publica la misma capa `git` con
  una versión nueva.

## Notas de distribución

- La capa es nativa y corre sin sandbox con los privilegios del usuario;
  instálala desde fuentes de confianza.
- La instalación desde catálogo compila el contenido commiteado del
  repositorio. Los cambios locales del árbol de trabajo solo se usan con
  `xfetch layer install .`.
- No hay un workflow de release de binarios separado en este repositorio; CI
  valida el crate y el índice del catálogo.
- El repositorio, la capa y el comando se llaman `git`.

## Documentos relacionados

- [Desarrollo](04-desarrollo.md)
- [Pruebas](05-pruebas.md)
- [Solución de problemas](07-solucion-de-problemas.md)
- [Estructura de la capa](estructura.md)
