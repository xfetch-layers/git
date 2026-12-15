# Arquitectura

[Índice de estructura](../estructura.md) · [English version](../../en/structure/01-architecture.md)

## Un repositorio, una capa

`xfetch-layers/git` publica **una capa** llamada `git`. Se instala una vez:

```bash
xfetch layer install git
```

y expone el comando top-level:

```bash
xfetch git [status|branch|tags|release|conflicts|since|stash|changelog|diffstat|contributors|commit|hooks|tracked-ignored|ignore|large|binary|worktrees|submodules|repo]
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

El crate es un pequeño **monolito modular feature-first**. El dominio git es una
sola rebanada vertical bajo `src/features/git/`, dividida por responsabilidad:

1. **Fachada de módulo.** `git/mod.rs` solo cablea el `GitFeature`, el string de
   uso y el re-export de `commands`. `dispatch.rs` enruta subcomandos,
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
   runner de capa lee `LayerRequest`, maneja `command`/`describe`/hooks y delega
   en la feature.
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
- El código queda libre de Markdown: la documentación vive bajo `docs/`.

No es ports-and-adapters ni clean architecture: no hay capas
domain/application/infrastructure. Es un **monolito modular feature-first con
fachadas de módulo y dispatch explícito de comandos**, con la documentación de
la feature en un árbol de docs separado.
