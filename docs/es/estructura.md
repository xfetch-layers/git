# Estructura

> X: **Monolito modular feature-first: un solo crate con la feature `git` como slice vertical que posee comandos, parseo, IO y tests; fachadas de módulo, dispatch explícito de comandos, un núcleo de protocolo delgado y la documentación de la feature separada del código en `docs/<lang>/features/`.**

## Dónde vive cada cosa

Cuatro territorios de primer nivel separan código, documentación, automatización
y metadatos de la capa. Las flechas explican qué pertenece a cada nivel y qué
puede vivir dentro.

```text
git/                                  -> raíz del repositorio: un crate, una capa instalable
├── Cargo.toml, Cargo.lock, xfetch-layer.json, index.json, README.md, CHANGELOG.md, LICENSE, SECURITY.md
│                                     -> crate, manifiesto de capa, entrada de catálogo, entrada e historial
├── .gitignore, .github/              -> reglas de ignore, dependabot y workflows ci/release
├── src/                              -> SOLO CÓDIGO: aquí no viven archivos Markdown
│   ├── main.rs                       -> punto de entrada del binario; llama a features::run()
│   └── features/                     -> núcleo de protocolo delgado + slice de feature git
│       ├── mod.rs, feature.rs, layer.rs -> trait de feature, runner de capa y protocolo
│       ├── util/                     -> helpers compartidos por concern (format, fs, semver)
│       └── git/                      -> fachada mod.rs, dispatch.rs, metadata.rs, classify.rs
│           ├── context/              -> runner acotado de git y helpers del modelo de repositorio
│           ├── state/                -> status, branch, tags, release, conflicts
│           ├── history/              -> since, stash, changelog, diffstat, contributors
│           ├── workflow/             -> commit, hooks
│           ├── hygiene/              -> tracked-ignored, ignore, large, binary
│           ├── workspace/            -> worktrees, submodules
│           └── remote/               -> repo (metadatos GitHub) y logos de lenguaje embebidos
├── docs/                             -> SOLO DOCUMENTACIÓN: espeja idiomas
│   ├── README.md                     -> índice de documentación
│   ├── en/                           -> guías 01–07, structure.md mapa/índice, features/git.md, structure/*.md
│   └── es/                           -> guías 01–07, estructura.md mapa/índice, features/git.md, structure/*.md
├── scripts/                          -> generate_catalog.py y ci.sh
└── .github/workflows/               -> ci.yml y release.yml
```

### Reglas de lugar y subdivisión

- **Los dominios no se mezclan.** El código vive en `src/`, la documentación en
  `docs/`, la automatización en `scripts/` y `.github/`, los metadatos en la
  raíz. Ningún `.md` pertenece a `src/`.
- **Una feature = una carpeta de código + un archivo de documentación por
  idioma.** La feature `git` vive en `src/features/git/` y se documenta en
  `docs/en/features/git.md` y `docs/es/features/git.md`. `mod.rs` es su fachada;
  los subcomandos se agrupan por responsabilidad (`state/`, `history/`,
  `workflow/`, `hygiene/`, `workspace/`, `remote/`), un archivo por comando más
  un `mod.rs` delgado; los helpers compartidos viven en `context/` y `util/`.
  Los tests van junto a su módulo.
- **La documentación espeja por idioma y audiencia.** `docs/en/` y `docs/es/`
  contienen guías generales, `structure.md`/`estructura.md` como mapa esencial e
  índice, `features/git.md` con morfología completa de comandos y `structure/`
  con los capítulos detallados enlazados abajo. `docs/README.md` indexa ambos
  idiomas.
- **Núcleo delgado, crecimiento explícito.** `main.rs`, `layer.rs`, `feature.rs`
  y `git/mod.rs` quedan finos; `dispatch.rs` enruta y `metadata.rs` posee la
  ayuda y metadata de comandos. Añadir un comando suma su módulo, registro, docs
  en ambos idiomas y tests.

## Resumen del resto

Esta página es el mapa esencial; el material restante está dividido en docs
enfocados:

- **Modelo y arquitectura:** una capa instalable con un único slice de feature
  `git`; monolito modular feature-first con fachadas, dispatch de comandos y
  collect → model → render. Solo inspecciona Git.
- **Código y empaquetado:** árbol completo, superficie y comportamiento de
  comandos, manifiesto de capa, entrada de catálogo y checklist de release.
- **Desarrollo y alcance:** añadir comandos, contratos de comandos, validación,
  instalación local, modelo de dependencia `xfetch-layer-api`, utilidades
  candidatas y límites con `dev`/`security`.

## Índice de detalle de estructura

- [01 Arquitectura](structure/01-architecture.md) — modelo, por qué existe, patrón de diseño y convenciones.
- [02 Layout del código](structure/02-code-layout.md) — árbol completo, núcleo, grupos de módulos, comandos y comportamiento.
- [03 Capa y release](structure/03-layer-and-release.md) — manifiesto, entrada de catálogo, fuentes de versión y checklist.
- [04 Desarrollo](structure/04-development.md) — añadir comandos, contratos, validación, instalación y dependencias.
- [05 Candidatas y límites](structure/05-candidates-and-boundaries.md) — utilidades candidatas y límites de capas.
