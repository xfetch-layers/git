# Layout del código

[Índice de estructura](../estructura.md) · [English version](../../en/structure/02-code-layout.md)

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
│   ├── en/
│   │   ├── 01-overview.md
│   │   ├── 02-usage.md
│   │   ├── 03-command-contracts.md
│   │   ├── 04-development.md
│   │   ├── 05-testing.md
│   │   ├── 06-release.md
│   │   ├── 07-troubleshooting.md
│   │   ├── structure.md
│   │   ├── features/
│   │   │   └── git.md
│   │   └── structure/
│   │       ├── 01-architecture.md
│   │       ├── 02-code-layout.md
│   │       ├── 03-layer-and-release.md
│   │       ├── 04-development.md
│   │       └── 05-candidates-and-boundaries.md
│   └── es/
│       ├── 01-vision-general.md
│       ├── 02-uso.md
│       ├── 03-contratos-de-comandos.md
│       ├── 04-desarrollo.md
│       ├── 05-pruebas.md
│       ├── 06-publicacion.md
│       ├── 07-solucion-de-problemas.md
│       ├── estructura.md
│       ├── features/
│       │   └── git.md
│       └── structure/
│           ├── 01-architecture.md
│           ├── 02-code-layout.md
│           ├── 03-layer-and-release.md
│           ├── 04-development.md
│           └── 05-candidates-and-boundaries.md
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
            │   ├── release.rs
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
- `git/mod.rs` cablea el trait de feature y el re-export de comandos.
- `git/dispatch.rs` mapea subcomandos a módulos de comando.
- `git/metadata.rs` posee la ayuda de la feature y la metadata de `describe`.
- `git/classify.rs` clasifica subjects de Conventional Commits.
- `util/` contiene resolución de rutas, tiempo, formato y helpers de semver.

La feature `git` se divide por responsabilidad:

| Módulo | Responsabilidad |
| --- | --- |
| `context/` | Runner de Git, modelo de repositorio, helpers de rama/estado |
| `state/` | `status`, `branch`, `tags`, `release`, `conflicts` |
| `history/` | `since`, `stash`, `changelog`, `diffstat`, `contributors` |
| `workflow/` | `commit`, `hooks` |
| `hygiene/` | `tracked-ignored`, `ignore`, `large`, `binary` |
| `workspace/` | `worktrees`, `submodules` |
| `remote/` | `repo` (metadatos de GitHub de solo lectura y logos embebidos) |

## Superficie de comandos

| Comando | Propósito |
| --- | --- |
| `xfetch git` / `status` | Repositorio, rama, commit, estado y upstream |
| `branch` | Ramas locales con upstream, ahead/behind y marcadores |
| `tags` | Tags, último tag y commits desde entonces |
| `release <version>` | Comprueba worktree limpio y tag de release |
| `conflicts` | Archivos con conflictos de merge sin resolver |
| `since [ref]` | Commits, archivos y autores desde una referencia |
| `stash` | Entradas de stash |
| `changelog` | Borrador de changelog desde commits convencionales |
| `diffstat [ref]` | Archivos y líneas cambiadas desde un ref o el working tree |
| `contributors` | Autores principales por cantidad de commits |
| `commit <msg>` | Valida un mensaje de commit |
| `hooks` | Hooks de git y su estado |
| `tracked-ignored` | Archivos trackeados que coinciden con `.gitignore` |
| `ignore <path>` | Explica qué regla de `.gitignore` coincide con un path |
| `large` | Archivos trackeados más grandes |
| `binary` | Archivos binarios trackeados |
| `worktrees` | Worktrees, ramas y estado |
| `submodules` | Submódulos y su estado |
| `repo <owner/repo>` | Metadatos de repositorio de GitHub, solo lectura |

## Comportamiento

- Ejecuta `git` desde el working directory del request.
- `status` falla fuera de un repositorio git; los comandos que no pueden correr
  devuelven un resultado vacío.
- Solo lectura: no commitea, no instala hooks, no hace fetch de remotos git ni
  imprime diffs.
- Una excepción de red: `repo` hace una consulta acotada y de solo lectura a la
  API de GitHub (más una consulta opcional de lenguajes); el resto permanece
  offline.
- La salida está acotada; las listas largas se recortan.
- La falta de upstream se muestra como `none` en texto y `null` en JSON.
- Todos los comandos aceptan `--json`; los errores de validación salen con
  código `2`.
