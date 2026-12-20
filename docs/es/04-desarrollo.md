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
commiteado del repositorio:

```bash
xfetch layer install git
```

Producción y las releases usan `xfetch-layer-api = "0.3.3"` desde crates.io.
Durante desarrollo multi-repo podés parchearla temporalmente a un checkout
local de la API con un `.cargo/config.toml` gitignoreado; la ruta de abajo es
solo un ejemplo y depende del layout de tu workspace:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../ruta/a/xfetch-cli/api/crates/layer-api" }
```

No commitees overrides locales: producción debe resolver el crate desde
crates.io.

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
4. Añade el archivo del comando en su grupo (`state/`, `history/`,
   `workflow/`, `hygiene/`, `workspace/` o `remote/`) y re-exportalo desde el
   `mod.rs` del grupo.
5. Añade tests junto al comando (`#[cfg(test)] mod tests`).
6. Actualiza `docs/en/features/git.md` y `docs/es/features/git.md` con la
   morfología completa de comandos, y extiende `02-uso.md`/`02-usage.md` y
   `03-contratos-de-comandos.md`/`03-command-contracts.md`. No pongas archivos
   Markdown bajo `src/features/`.
7. Ejecuta `bash scripts/ci.sh`.

No edites `src/main.rs`, `src/features/layer.rs` ni `src/features/feature.rs`
para un comando normal. No añadas un crate ni una entrada de catálogo por
comando.

## Convenciones de módulos

- `context/` es dueño del runner acotado de `git` y del modelo de repositorio.
- Los grupos de comandos mantienen un archivo por comando más una fachada
  `mod.rs` delgada.
- No viven archivos Markdown bajo `src/`: la referencia de la feature es
  `docs/en/features/git.md` y `docs/es/features/git.md`, y los capítulos de
  estructura viven bajo `docs/<lang>/structure/`.
- Mantén `main.rs`, `layer.rs`, `feature.rs` y `mod.rs` finos; `git/mod.rs`
  cablea la feature, `dispatch.rs` enruta y `metadata.rs` posee ayuda/describe.
- Las constantes y límites viven en el módulo que los posee.
- Los comandos son de solo lectura. Nunca imprimas diffs, modifiques el
  worktree ni instales hooks. Mantené los comandos offline excepto la consulta
  explícita `remote/repo`, que debe ser acotada y de solo lectura.
- `remote/repo` mantiene un logo de bloques por lenguaje en `remote/repo/logos/`.
  Usá solo espacios y los medios bloques `█`, `▀` y `▄`, de como máximo 24
  columnas y 12 líneas, sin espacios finales; se embeben en tiempo de
  compilación. El arte se genera a partir de los logos vectoriales oficiales
  (Simple Icons/Logos vía Iconify) en tiempo de desarrollo; las marcas
  pertenecen a sus dueños.
- La ausencia de upstream es `none` en texto y `null` en JSON.

## Validación local

```bash
bash scripts/ci.sh
```

Ver [Pruebas](05-pruebas.md) para los comandos individuales y
[Publicación](06-publicacion.md) para la checklist de release.
