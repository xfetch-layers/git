# Pruebas de git

La capa `git` se valida localmente y en CI. Los tests viven junto al archivo de
comando que ejercitan bajo `#[cfg(test)] mod tests`.

## Comprobaciones locales

Ejecuta el CI local completo:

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

Comandos individuales:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --nocapture
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## Qué se cubre

- Parsers de la salida de `git` de cada comando, incluidos casos vacíos y
  líneas mal formadas.
- Comandos de estado (`status`, `branch`, `tags`, `release`, `conflicts`).
- Comandos de historial (`since`, `stash`, `changelog`, `diffstat`,
  `contributors`).
- Validación de workflow (`commit`, `hooks`).
- Higiene (`tracked-ignored`, `ignore`, `large`, `binary`).
- Estado de workspace (`worktrees`, `submodules`).
- Caminos de salida JSON y texto.
- Paridad de generación de catálogo y sintaxis JSON.
- Protocolo de capa mediante el comportamiento compartido
  `Feature`/`LayerResponse`; la capa no tiene un crate `tests/` separado.

## CI

`.github/workflows/ci.yml` corre en pushes a `main` y pull requests a `main` o
`dev`. Corre en Ubuntu con un checkout hermano de `xfetch-cli/api` en `dev`,
parchea `xfetch-layer-api` a ese checkout, instala Rust stable con `rustfmt` y
`clippy`, y ejecuta `scripts/ci.sh`.

El check de catálogo falla si `index.json` está desactualizado respecto de
`xfetch-layer.json` y el generador.

## Añadir tests

- Pon los tests en el módulo que ejercitan con `#[cfg(test)] mod tests`.
- Cubre éxito, resultados vacíos, upstream ausente y entrada inválida.
- Los fallos de validación deben comprobar el código de salida `2` y un mensaje
  útil.
- Parsea la salida JSON y comprueba claves/valores en lugar de comparar blobs
  completos.
- Mantén los fixtures pequeños y locales al test.

## Solución de problemas al probar

- Los tests que llaman a `git` necesitan el binario Git en `PATH`.
- Fallos del check de catálogo significan que `index.json` está obsoleto;
  ejecuta `python3 scripts/generate_catalog.py`.
- Los warnings de Clippy se tratan como errores; corrígelos antes de commitear.
