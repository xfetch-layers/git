# Estructura de la capa git

## Un repositorio, una capa

`xfetch-layers/git` publica **una capa** llamada `git`. Se instala una vez:

```bash
xfetch layer install git
```

y expone el comando top-level:

```bash
xfetch git [status|branch|tags|conflicts|since|stash|changelog|diffstat|contributors|commit|hooks|tracked-ignored|ignore|large|binary|worktrees|submodules|repo]
```

El repositorio, la capa y el comando comparten el nombre `git`:

- repositorio: `xfetch-layers/git`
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

1. **Fachada de módulo.** `git/mod.rs` solo cablea el `GitFeature`, el string
   de uso y el re-export de `commands`. `dispatch.rs` enruta subcomandos,
   `metadata.rs` posee la ayuda y la metadata de comandos, y `classify.rs`
   guarda el clasificador compartido de Conventional Commits. Los submódulos
   quedan privados para que los refactors sean locales.
2. **Una responsabilidad por comando.** `context/` posee el runner de git y el
   modelo del repositorio; los grupos de comandos (`state/`, `history/`,
   `workflow/`, `hygiene/`, `workspace/`, `remote/`) mantienen un archivo por
   comando más una fachada `mod.rs` delgada. Los helpers compartidos viven en
   `util/` (`format`, `fs`, `semver`).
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
- `git/mod.rs` se mantiene fino; `dispatch.rs` y `metadata.rs` poseen el
  enrutamiento y la ayuda.
- `util/` se divide por incumbencia (`format`, `fs`, `semver`) y se re-exporta
  mediante una fachada.

## Layout del repositorio

```text
git/
├── Cargo.toml
├── Cargo.lock
├── xfetch-layer.json
├── index.json
├── README.md
├── CHANGELOG.md
├── LICENSE
├── SECURITY.md
├── .gitignore
├── .github/
│   ├── dependabot.yml
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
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
        │   ├── format.rs
        │   ├── fs.rs
        │   └── semver.rs
        └── git/
            ├── mod.rs
            ├── README.md
            ├── classify.rs
            ├── dispatch.rs
            ├── metadata.rs
            ├── context/
            │   ├── mod.rs
            │   ├── git.rs
            │   ├── status.rs
            │   ├── info.rs
            │   └── refs.rs
            ├── state/
            │   ├── mod.rs
            │   ├── status.rs
            │   ├── branch.rs
            │   ├── tags.rs
            │   └── conflicts.rs
            ├── history/
            │   ├── mod.rs
            │   ├── since.rs
            │   ├── stash.rs
            │   ├── changelog.rs
            │   ├── diffstat.rs
            │   ├── contributors.rs
            │   └── shortlog.rs
            ├── workflow/
            │   ├── mod.rs
            │   ├── commit.rs
            │   ├── validate.rs
            │   └── hooks.rs
            ├── hygiene/
            │   ├── mod.rs
            │   ├── tracked_ignored.rs
            │   ├── ignore.rs
            │   ├── large.rs
            │   ├── binary.rs
            │   └── sniff.rs
            ├── workspace/
            │   ├── mod.rs
            │   ├── worktrees.rs
            │   └── submodules.rs
            └── remote/
                ├── mod.rs
                └── repo/
                    ├── mod.rs
                    ├── args.rs
                    ├── config.rs
                    ├── fetch.rs
                    ├── logo.rs
                    ├── model.rs
                    ├── parse.rs
                    ├── render.rs
                    └── logos/
                        └── *.txt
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
| `conflicts` | Archivos con conflictos de merge sin resolver |
| `since [ref]` | Commits, archivos y autores desde una referencia |
| `stash` | Entradas de stash |
| `changelog` | Borrador de changelog desde commits convencionales |
| `diffstat [ref]` | Archivos y líneas cambiadas desde un ref o el working tree |
| `contributors` | Autores principales por cantidad de commits |
| `commit <msg>` | Valida un mensaje de commit |
| `hooks` | Hooks de git y su estado |
| `tracked-ignored` | Archivos trackeados que matchean `.gitignore` |
| `ignore <path>` | Explica qué regla de `.gitignore` matchea un path |
| `large` | Archivos trackeados más grandes |
| `binary` | Archivos binarios trackeados |
| `worktrees` | Worktrees, ramas y estado |
| `submodules` | Submódulos y su estado |
| `repo <owner/repo>` | Metadatos de repositorio de GitHub, solo lectura |

Todos aceptan `--json`. Los errores de validación salen con código `2`.

## Comportamiento

- Ejecuta `git` desde el working directory del request.
- `status` falla fuera de un repositorio git; los comandos que no pueden correr
  devuelven un resultado vacío.
- Solo lectura: no commitea, no instala hooks, no hace fetch de remotos git ni
  imprime diffs.
- Una excepción de red: `repo` hace una consulta acotada y de solo lectura a la
  API de GitHub; el resto de los comandos permanece offline.
- La salida está acotada; las listas largas se recortan.
- La falta de upstream se muestra como `none` en texto y `null` en JSON.

## Utilidades git candidatas

La primera tanda ya está implementada: `conflicts`, `diffstat`, `contributors`,
`ignore`, `worktrees` y `submodules`. Quedan estos agregados de solo lectura que
encajan en esta capa y no se solapan con `dev` ni `security`:

| Candidato | Comando | Notas |
| --- | --- | --- |
| Actividad | `xfetch git activity` | Conteo de commits por período del historial local. |
| Hotspots | `xfetch git hotspots` | Archivos modificados con más frecuencia. |
| LFS | `xfetch git lfs` | Archivos y punteros LFS, sin red. |
| Shallow | `xfetch git shallow` | Estado de clon shallow. |
| Sparse checkout | `xfetch git sparse` | Estado de sparse-checkout. |

La capa `security` posee inventario, hashing, firma, secretos, metadata de
archivos y claves SSH. Esta capa no debe leer secretos ni reportar metadata de
seguridad.

## Manifest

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

## Validación

```bash
bash scripts/ci.sh
```

El script corre `cargo fmt --check`, `cargo clippy --all-targets -D warnings`,
`cargo test`, la verificación del catálogo y un chequeo de sintaxis JSON.
