# Structure

> X: **Feature-first modular monolith: one crate with the git feature as a vertical slice that owns commands, parsing, IO and tests; module façades, explicit command dispatch, a thin protocol core, and the feature's documentation separated from code under `docs/<lang>/features/`.**

## Where everything lives

Four top-level territories separate code, documentation, automation and layer
metadata. Arrows explain what belongs at each level and what may live inside.

```text
git/                                  -> repository root: one crate, one installable layer
├── Cargo.toml, Cargo.lock, xfetch-layer.json, index.json, README.md, CHANGELOG.md, LICENSE, SECURITY.md
│                                     -> crate, layer manifest, catalog entry, entry point and history
├── .gitignore, .github/              -> ignore rules, dependabot and ci/release workflows
├── src/                              -> CODE ONLY: no Markdown files live here
│   ├── main.rs                       -> binary entry point; calls features::run()
│   └── features/                     -> thin protocol core + single git feature slice
│       ├── mod.rs, feature.rs, layer.rs -> feature trait, layer runner and protocol
│       ├── util/                     -> shared helpers by concern (format, fs, semver)
│       └── git/                      -> mod.rs façade, dispatch.rs, metadata.rs, classify.rs
│           ├── context/              -> bounded git runner and repository model helpers
│           ├── state/                -> status, branch, tags, release, conflicts
│           ├── history/              -> since, stash, changelog, diffstat, contributors
│           ├── workflow/             -> commit, hooks
│           ├── hygiene/              -> tracked-ignored, ignore, large, binary
│           ├── workspace/            -> worktrees, submodules
│           └── remote/               -> repo (GitHub metadata) and embedded language logos
├── docs/                             -> DOCUMENTATION ONLY: mirrors languages
│   ├── README.md                     -> documentation index
│   ├── en/                           -> guides 01–07, structure.md map/index, features/git.md, structure/*.md
│   └── es/                           -> guides 01–07, estructura.md map/index, features/git.md, structure/*.md
├── scripts/                          -> generate_catalog.py and ci.sh
└── .github/workflows/               -> ci.yml and release.yml
```

### Rules of place and subdivision

- **Domains never mix.** Code lives under `src/`, docs under `docs/`, automation
  under `scripts/` and `.github/`, metadata at the root. No `.md` file belongs
  under `src/`.
- **One feature = one code folder + one doc file per language.** The `git`
  feature lives in `src/features/git/` and is documented in
  `docs/en/features/git.md` and `docs/es/features/git.md`. `mod.rs` is its
  façade; subcommands are grouped by responsibility (`state/`, `history/`,
  `workflow/`, `hygiene/`, `workspace/`, `remote/`), one file per command plus a
  thin `mod.rs`; shared helpers live in `context/` and `util/`. Tests stay
  beside their module.
- **Docs mirror by language and audience.** `docs/en/` and `docs/es/` each hold
  general guides, `structure.md`/`estructura.md` as essential map and index,
  `features/git.md` with full command morphology, and `structure/` with the
  detailed chapters linked below. `docs/README.md` indexes both languages.
- **Thin core, explicit growth.** `main.rs`, `layer.rs`, `feature.rs` and
  `git/mod.rs` stay thin; `dispatch.rs` routes and `metadata.rs` owns help and
  command metadata. Adding a command adds its module, registration, docs in both
  languages and tests.

## Summary of the rest

This page is the essential map; remaining material is split into focused docs:

- **Model and architecture:** one installable layer with one `git` feature
  slice; feature-first modular monolith with façades, command dispatch and
  collect → model → render. It only inspects Git.
- **Code and packaging:** full repository tree, command surface and behavior,
  layer manifest, catalog entry and release checklist.
- **Development and scope:** adding commands, command contracts, validation,
  local install, `xfetch-layer-api` dependency model, candidate utilities and
  the boundary with `dev`/`security`.

## Structure detail index

- [01 Architecture](structure/01-architecture.md) — model, why it exists, design pattern and conventions.
- [02 Code layout](structure/02-code-layout.md) — full tree, protocol core, module groups, command surface and behavior.
- [03 Layer and release](structure/03-layer-and-release.md) — manifest, catalog entry, version sources and release checklist.
- [04 Development](structure/04-development.md) — adding commands, contracts, validation, install and dependencies.
- [05 Candidates and boundaries](structure/05-candidates-and-boundaries.md) — candidate git utilities and layer boundaries.
