# Desarrollo de git

Esta página cubre el flujo de desarrollo diario de la capa `git`. La
arquitectura y el layout de módulos están en
[Estructura de la capa](estructura.md); esta página se centra en compilar,
extender y validar la capa.

## Requisitos

- Rust con soporte de edition 2024 (CI usa stable).
- Git en `PATH` para pruebas locales.
- xfetch 1.0.5 o superior para instalar y ejecutar la capa.
- Python 3 para `scripts/generate_catalog.py`.
- `rustfmt` y `clippy`.

## Compilar e instalar localmente

```bash
cargo build --release
xfetch layer install .
xfetch git --short
```

`xfetch layer install .` compila el árbol de trabajo e instala el binario
nativo. Una instalación desde catálogo por nombre solo ve el contenido
commiteado del repositorio. Como la ruta de catálogo de este repositorio aún no
está publicada, instala desde el repositorio explícitamente:

```bash
xfetch layer install git --repo https://github.com/xfetch-layers/git.git
```

La dependencia publicada es `xfetch-layer-api = "0.3.3"` desde crates.io.
Durante desarrollo multi-repo puedes parchearla a un checkout local de la API
con un `.cargo/config.toml` gitignoreado:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
```

## Añadir un comando

1. Elige el grupo de responsabilidad bajo `src/features/git/` (`state`,
   `history`, `workflow`, `hygiene` o `workspace`).
2. Implementa el comando ahí, reutilizando el runner y modelo de repositorio
   compartidos de `context`.
3. Regístralo en `src/features/git/mod.rs`:
   - el match de dispatch del subcomando;
   - el texto de ayuda y los metadatos del comando;
   - la cadena de uso.
4. Añade tests junto al módulo (`#[cfg(test)] mod tests`).
5. Actualiza el README de la feature, `02-uso.md` y
   `03-contratos-de-comandos.md`.
6. Ejecuta `bash scripts/ci.sh`.

No edites `src/main.rs`, `src/features/layer.rs` ni `src/features/feature.rs`
para un comando normal. No añadas un crate ni una entrada de catálogo por
comando.

## Convenciones de módulos

- `context/` es dueño del runner acotado de `git` y del modelo de repositorio.
- Los grupos de comandos son dueños de sus parsers, render y tests.
- Mantén `main.rs`, `layer.rs`, `feature.rs` y `mod.rs` finos; `git/mod.rs`
  despacha y es dueño de la ayuda/metadatos de describe.
- Las constantes y límites viven en el módulo que los posee.
- Los comandos son de solo lectura y offline. Nunca imprimas diffs, modifiques
  el worktree, instales hooks ni accedas a la red.
- La ausencia de upstream es `none` en texto y `null` en JSON.

## Validación local

```bash
bash scripts/ci.sh
```

Ver [Pruebas](05-pruebas.md) para los comandos individuales y
[Publicación](06-publicacion.md) para la checklist de release.
