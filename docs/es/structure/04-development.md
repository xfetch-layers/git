# Desarrollo

[Índice de estructura](../estructura.md) · [English version](../../en/structure/04-development.md)

## Requisitos

- Rust con soporte de edition 2024 (CI usa stable).
- Git en `PATH` para pruebas locales.
- xfetch 1.0.5 o superior para instalar y ejecutar la capa.
- Python 3 para `scripts/generate_catalog.py`.
- `rustfmt` y `clippy`.

## Añadir un comando

1. Elige el grupo de responsabilidad bajo `src/features/git/` (`state`,
   `history`, `workflow`, `hygiene`, `workspace` o `remote`).
2. Implementa el comando ahí, reutilizando el runner y modelo de repositorio
   compartidos de `context`.
3. Regístralo en la fachada del módulo git:
   - el match de dispatch del subcomando en `src/features/git/dispatch.rs`;
   - el texto de ayuda y los metadatos del comando en
     `src/features/git/metadata.rs`;
   - la cadena de uso en `src/features/git/mod.rs`.
4. Añade el archivo del comando en su grupo y re-exportalo desde el `mod.rs` del
   grupo.
5. Añade tests junto al comando (`#[cfg(test)] mod tests`).
6. Añade su documentación en `docs/en/features/git.md` y
   `docs/es/features/git.md` con la morfología completa del comando, y extiende
   `02-usage.md`/`02-uso.md` y `03-command-contracts.md`/
   `03-contratos-de-comandos.md`. No pongas archivos Markdown bajo
   `src/features/`.
7. Ejecuta `bash scripts/ci.sh`.

No edites `src/main.rs`, `src/features/layer.rs` ni `src/features/feature.rs`
para un comando normal. No añadas un crate ni una entrada de catálogo por
comando.

## Contratos de comandos

Cada comando:

- ejecuta `git` localmente desde el directorio de trabajo del `LayerRequest`;
- acepta `-h`/`--help` y `--json`;
- imprime resultados en stdout y diagnósticos en stderr;
- devuelve código `2` para argumentos inválidos o errores de validación;
- es de solo lectura: sin commits, instalación de hooks, fetches git, checkouts,
  diffs ni escrituras al repositorio; todos los comandos son offline excepto
  `repo`, que hace consultas de solo lectura a la API de GitHub;
- acota la salida de subprocesos y limita listas largas;
- emite `none` para texto ausente y `null` en JSON.

Los contratos por grupo están detallados en
[Contratos de comandos](../03-contratos-de-comandos.md). Puntos destacados:

- `status` requiere repositorio y falla fuera de uno; `branch` calcula
  ahead/behind solo con upstream; `tags` marca tags semver; `release <version>`
  comprueba worktree limpio y tag `v<version>`/`<version>` y sale con `2` si
  alguno falla; `conflicts` informa rutas de merge sin resolver.
- `since`, `stash`, `changelog`, `diffstat` y `contributors` solo leen historial
  local; referencias inválidas salen con `2`.
- `commit <mensaje>` valida sin crear commits (`--free` solo comprueba
  estructura); `hooks` informa estado sin instalar hooks.
- `tracked-ignored`, `ignore`, `large` y `binary` nunca leen secretos ni suben
  contenido de archivos.
- `worktrees` y `submodules` son offline y de solo lectura.
- `repo <owner/repo|url>` es el único comando con red; es acotado, de solo
  lectura y usa `GH_TOKEN`/`GITHUB_TOKEN` solo para ampliar el límite de tasa.

## Validación

```bash
bash scripts/ci.sh
```

Ejecuta:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

## Instalación local

```bash
cargo build --release
xfetch layer install .
xfetch git --short
```

La ruta directa usa el working tree. Un install por nombre desde catálogo solo
ve el contenido commiteado del repositorio:

```bash
xfetch layer install git
```

## Modelo de dependencias

`Cargo.toml` declara la versión publicada:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
```

Producción y las releases usan la dependencia de crates.io de arriba. El
desarrollo local puede usar temporalmente un `.cargo/config.toml` ignorado por
git; la ruta es un ejemplo y depende del layout de tu workspace:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../ruta/a/xfetch-cli/api/crates/layer-api" }
```

La CI genera el mismo patch desde un clon hermano de la API.
