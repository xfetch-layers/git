# Capa y release

[Índice de estructura](../estructura.md) · [English version](../../en/structure/03-layer-and-release.md)

## Manifiesto de la capa

`xfetch-layer.json` en la raíz del repositorio:

```json
{
  "manifest_version": 1,
  "name": "git",
  "version": "0.2.0",
  "description": "Git repository state, history and hygiene for xfetch",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.3.3",
  "min_xfetch_version": "1.0.5",
  "limits": {
    "timeout_ms": 30000,
    "memory_mb": 64,
    "output_kb": 128,
    "host_call_kb": 64
  }
}
```

El repositorio, el nombre del manifiesto, el nombre de instalación y el binario
usan `git`:

```text
xfetch-layer-git
```

## Entrada de catálogo

`index.json` contiene exactamente una entrada:

```json
{
  "schema_version": 1,
  "catalog_version": "0.1.0",
  "entries": [
    {
      "name": "git",
      "description": "Git repository state, history and hygiene for xfetch",
      "version": "0.2.0",
      "kind": "layer",
      "runtime": "native",
      "path": ".",
      "install": "git",
      "sdk_version": "0.3.3",
      "min_xfetch_version": "1.0.5"
    }
  ]
}
```

`path` es `.` porque la raíz del repositorio es el source de la capa.
`catalog_version` es la versión del documento de catálogo, independiente de la
versión de la capa.

Generación:

```bash
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## Fuentes de versión

La versión de la capa debe coincidir en:

- `Cargo.toml` (`package.version`)
- `xfetch-layer.json` (`version`)
- `index.json` (`entries[0].version`)

La versión actual de la capa es **0.2.0**. Sube la minor para un comando o
cambio de comportamiento nuevo y la patch para arreglos. Mantén `sdk_version`
(`0.3.3`) y `min_xfetch_version` (`1.0.5`) correctos en el manifiesto y en la
entrada de catálogo. No crees una entrada de catálogo nueva por comando.

## Checklist de release

1. Sube `version` en `Cargo.toml` y `xfetch-layer.json`.
2. Regenera el catálogo con `python3 scripts/generate_catalog.py`.
3. Actualiza `CHANGELOG.md` con la fecha y los cambios.
4. Ejecuta `bash scripts/ci.sh`.
5. Commitea los cambios de versión, changelog e índice en `dev`.
6. Crea y sube el tag (`vX.Y.Z`) en `main` y publica el release. `release.yml`
   es manual (`workflow_dispatch`), solo corre en `main`, valida el tag contra
   los archivos de versión y sube artefactos `tar.gz` con sumas sha256 para
   Linux, macOS y Windows.
7. Verifica que la ruta resuelve desde `xfetch-layers/catalog` con
   `xfetch layer install git`, y opcionalmente verifica la preparación Git con
   `xfetch git release <version>`.
