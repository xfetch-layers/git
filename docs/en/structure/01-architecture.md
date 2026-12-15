# Architecture

[Structure index](../structure.md) · [Español](../../es/structure/01-architecture.md)

## One repository, one layer

`xfetch-layers/git` publishes **one layer** named `git`. It is installed once:

```bash
xfetch layer install git
```

and exposes the top-level command:

```bash
xfetch git [status|branch|tags|release|conflicts|since|stash|changelog|diffstat|contributors|commit|hooks|tracked-ignored|ignore|large|binary|worktrees|submodules|repo]
```

The repository, layer and command share the name `git`:

- repository: `xfetch-layers/git`
- layer name: `git`
- installed binary: `xfetch-layer-git`
- command: `xfetch git ...`

The core resolves the first top-level token as a layer name, so a layer can only
expose one top-level command. `xfetch git` exists because this repository ships
a layer named `git`, not because a `dev` layer was renamed.

## Why this model

- One install, one update, one version for the git surface.
- No `dev` prefix in every invocation.
- Independent catalog entry and release train.
- Shared JSON, help and tests inside one crate.
- The layer can grow its git subcommands without changing the core.

## Architecture and design pattern

The crate is a small **feature-first modular monolith**. The git domain is one
vertical slice under `src/features/git/`, split by responsibility:

1. **Module façade.** `git/mod.rs` only wires the `GitFeature`, the usage string
   and the `commands` re-export. `dispatch.rs` routes subcommands,
   `metadata.rs` owns help and command metadata, and `classify.rs` holds the
   shared Conventional Commit classifier. Submodules stay private so refactors
   remain local.
2. **One responsibility per command.** `context/` owns the git runner and the
   repository model; the command groups (`state/`, `history/`, `workflow/`,
   `hygiene/`, `workspace/`, `remote/`) keep one file per command plus a thin
   `mod.rs` façade. Shared helpers live in `util/` (`format`, `fs`, `semver`).
3. **Command pattern.** `GitFeature` implements the internal `Feature` trait
   (`name`, `summary`, `run`, `describe`) and exposes a `static FEATURE`. The
   layer runner reads `LayerRequest`, handles `command`/`describe`/hooks and
   delegates to the feature.
4. **Collect → model → render.** Commands run bounded `git` subprocesses, build
   a small JSON model and render text or `--json` output. Parsers and validators
   are separate from IO.

Conventions:

- Tests live next to the module they exercise in `#[cfg(test)] mod tests`.
- Limits and constants live in the module that owns them.
- `main.rs`, `layer.rs` and `feature.rs` stay thin.
- `git/mod.rs` stays thin; `dispatch.rs` and `metadata.rs` own routing and help.
- `util/` is split by concern (`format`, `fs`, `semver`) and re-exported
  through a façade.
- Code stays free of Markdown: documentation lives under `docs/`.

This is not a ports-and-adapters or clean-architecture setup: there is no
domain/application/infrastructure layering. It is a **feature-first modular
monolith with module façades and explicit command dispatch**, with the feature
documentation kept in a separate docs tree.
