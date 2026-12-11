# Estructura de la capa git

## Un repositorio, una capa

`xfetch-layers/github` publica **una capa** llamada `git`. Se instala una vez:

```bash
xfetch layer install git
```

y expone el comando top-level:

```bash
xfetch git [status|branch|tags|since|stash|changelog|commit|hooks|tracked-ignored|large|binary]
```

El nombre del repositorio (`github`) es una etiqueta de catálogo/ruta. Lo que el
core resuelve es el nombre de la capa y el binario instalado:

- nombre de capa: `git`
- binario instalado: `xfetch-layer-git`
- comando: `xfetch git ...`

El core resuelve el primer token como nombre de capa, así que una capa solo
puede exponer un comando top-level. `xfetch git` existe porque este repositorio
publica una capa llamada `git`, no porque se haya renombrado `dev`.

## Por qué este modelo

- Una instalación, una actualización y una versión para toda la superficie git.
- Sin el prefijo `dev` en cada invocación.
- Entry de catálogo y tren de release independientes.
- JSON, ayuda y tests compartidos dentro de un crate.
- La capa puede crecer en subcomandos git sin tocar el core.

## Arquitectura y patrón de diseño

El crate es un **monolito modular feature-first** pequeño. El dominio git es
una sola rebanada vertical bajo `src/features/git/`, dividida por
responsabilidad:

1. **Fachada de módulo.** `git/mod.rs` expone una superficie chica: el
   `GitFeature`, el string de uso, la metadata de comandos y `execute`. Los
   submódulos quedan privados para que los refactors sean locales.
2. **Una responsabilidad por módulo.** `context/` posee el runner de git y el
   modelo del repositorio, `state/` posee status/branch/tags, `history/` posee
   since/stash/changelog, `workflow/` posee commit/hooks y `hygiene/` posee
   tracked-ignored/large/binary.
3. **Patrón comando.** `GitFeature` implementa el trait interno `Feature`
   (`name`, `summary`, `run`, `describe`) y expone un `static FEATURE`. El
   runner de capa lee `LayerRequest`, maneja `command`/`describe`/hooks y
   delega en la feature.
4. **Colectar → modelar → renderizar.** Los comandos ejecutan subprocesos git
   acotados, arman un modelo JSON chico y renderizan texto o `--json`. Los
   parsers y validadores están separados del IO.

Convenciones:

- Los tests viven junto al módulo que prueban en `#[cfg(test)] mod tests`.
- Los límites y constantes viven en el módulo que los posee.
- `main.rs`, `layer.rs` y `feature.rs` se mantienen finos.
- `util/` se divide por incumbencia (`fs`, `semver`) y se re-exporta mediante
  una fachada.

## Layout del repositorio

```text
github/
├── Cargo.toml
├── Cargo.lock
├── xfetch-layer.json
├── index.json
├── README.md
├── CHANGELOG.md
├── .gitignore
├── .github/workflows/ci.yml
├── scripts/
│   ├── generate_catalog.py
│   └── ci.sh
├── docs/
│   ├── README.md
│   ├── en/structure.md
│   └── es/estructura.md
└── src/
    ├── main.rs
    └── features/
        ├── mod.rs
        ├── feature.rs
        ├── layer.rs
        ├── util/
        │   ├── mod.rs
        │   ├── fs.rs
        │   └── semver.rs
        └── git/
            ├── mod.rs
            ├── README.md
            ├── context/
            │   ├── mod.rs
            │   ├── git.rs
            │   ├── status.rs
            │   ├── info.rs
            │   └── refs.rs
            ├── state/mod.rs
            ├── history/mod.rs
            ├── workflow/mod.rs
            └── hygiene/mod.rs
```

### `src/main.rs`

El punto de entrada solo llama a `features::run()`.

### `src/features/`

- `feature.rs` define el trait interno `Feature`.
- `layer.rs` lee `LayerRequest`, maneja `command`, `describe`, `pre_fetch` y
  `post_render`, invoca la feature git y escribe un `LayerResponse`.
- `git/mod.rs` despacha subcomandos y posee la ayuda y metadata de la feature.
- `util/` contiene resolución de rutas, tiempo y helpers de semver.

## Superficie de comandos

| Comando | Propósito |
| --- | --- |
| `xfetch git` / `status` | Repositorio, rama, commit, estado y upstream |
| `branch` | Ramas locales con upstream, ahead/behind y marcadores |
| `tags` | Tags, último tag y commits desde entonces |
| `since [ref]` | Commits, archivos y autores desde una referencia |
| `stash` | Entradas de stash |
| `changelog` | Borrador de changelog desde commits convencionales |
| `commit <msg>` | Valida un mensaje de commit |
| `hooks` | Hooks de git y su estado |
| `tracked-ignored` | Archivos trackeados que matchean `.gitignore` |
| `large` | Archivos trackeados más grandes |
| `binary` | Archivos binarios trackeados |

Todos aceptan `--json`. Los errores de validación salen con código `2`.

## Comportamiento

- Ejecuta `git` desde el working directory del request.
- `status` falla fuera de un repositorio git; los comandos que no pueden correr
  devuelven un resultado vacío.
- Solo lectura: no commitea, no instala hooks, no usa red ni imprime diffs.
- La salida está acotada; las listas largas se recortan.
- La falta de upstream se muestra como `none` en texto y `null` en JSON.

## Utilidades git candidatas

Agregados de solo lectura que encajan en esta capa y no se solapan con `dev` ni
`security`:

| Candidato | Comando | Notas |
| --- | --- | --- |
| Resumen de diff | `xfetch git diffstat [ref]` | Resumen acotado de archivos y líneas desde un ref. |
| Contribuidores | `xfetch git contributors` | Resumen acotado de autores/commits del historial local. |
| Actividad | `xfetch git activity` | Conteo de commits por período del historial local. |
| Worktrees | `xfetch git worktrees` | Lista worktrees y su estado. |
| Submódulos | `xfetch git submodules` | Lista submódulos y su estado. |

La capa `security` posee inventario, hashing, firma, secretos, metadata de
archivos y claves SSH. Esta capa no debe leer secretos ni reportar metadata de
seguridad.

## Manifest

```json
{
  "manifest_version": 1,
  "name": "git",
  "version": "0.1.0",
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

## Validación

```bash
bash scripts/ci.sh
```

El script corre `cargo fmt --check`, `cargo clippy --all-targets -D warnings`,
`cargo test`, la verificación del catálogo y un chequeo de sintaxis JSON.
