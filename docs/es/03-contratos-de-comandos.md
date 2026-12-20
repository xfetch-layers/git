# Contratos de comandos de git

`git` es una feature: un slice vertical bajo `src/features/git/` que implementa
el trait interno `Feature` (`name`, `summary`, `run`, `describe`) con un
`static FEATURE`. El runner de `layer.rs` maneja el protocolo y delega.

La feature se divide por responsabilidad:

| Módulo | Responsabilidad |
| --- | --- |
| `context/` | Runner de Git, modelo de repositorio, helpers de rama/estado |
| `state/` | `status`, `branch`, `tags`, `release`, `conflicts` |
| `history/` | `since`, `stash`, `changelog`, `diffstat`, `contributors` |
| `workflow/` | `commit`, `hooks` |
| `hygiene/` | `tracked-ignored`, `ignore`, `large`, `binary` |
| `workspace/` | `worktrees`, `submodules` |
| `remote/` | `repo` (metadatos de GitHub, solo lectura) |

La sintaxis y opciones detalladas están en [Uso](02-uso.md) y la morfología
completa de comandos en la [referencia de la feature git](features/git.md); el
layout de módulos en [Estructura de la capa](estructura.md).

## Contrato común

Cada comando:

- ejecuta `git` localmente desde el directorio de trabajo del `LayerRequest`;
- acepta `-h`/`--help` y `--json`;
- imprime resultados en stdout y diagnósticos en stderr;
- devuelve código `2` para argumentos inválidos o errores de validación;
- es de solo lectura: sin commits, instalación de hooks, fetches git, checkouts,
  diffs ni escrituras al repositorio; todos los comandos son offline excepto
  `repo`, que hace una consulta de solo lectura a la API de GitHub;
- acota la salida de subprocesos y limita listas largas;
- emite `none` para texto ausente y `null` en JSON.

## Contratos de estado

- `status` requiere un repositorio Git y falla fuera de uno. Informa contadores
  de estado, upstream y ahead/behind; `--short` es un resumen de una línea.
- `branch` lista ramas locales y calcula ahead/behind solo si existe upstream.
  La ausencia de upstream es `none`/`null`.
- `tags` informa tags, el último tag y commits desde él. Los tags no semver se
  listan igualmente con `semver: false`.
- `release <version>` requiere un repositorio Git y comprueba un worktree limpio
  y la existencia del tag `v<version>` o `<version>`. Informa `checks[]` con
  `ok`/`warn` y sale con `2` si alguna comprobación falla; nunca crea tags.
- `conflicts` informa rutas de merge sin resolver; un resultado vacío es éxito.

## Contratos de historial

- `since` usa el último tag, luego `HEAD~10` si esa revisión existe y, si no,
  el commit raíz, salvo que se pase una referencia. Una referencia inválida es
  error.
- `stash` lista entradas sin aplicarlas, borrarlas ni imprimir diffs.
- `changelog` usa el último tag y luego todo el historial. Agrupa los tipos
  convencionales conocidos y deja el resto en `other`.
- `diffstat` compara contra `HEAD` o el árbol de trabajo si no hay referencia;
  las entradas binarias se marcan.
- `contributors` lista los autores principales, limitado por `--limit` (por
  defecto 20). No consulta mailmap ni red.

## Contratos de workflow

- `commit <mensaje>` solo valida el mensaje; nunca crea un commit. Por defecto
  aplica Conventional Commits; `--free` solo comprueba la estructura. Los
  mensajes inválidos salen con `2`.
- `hooks` informa el directorio de hooks, `core.hooksPath` personalizado, hooks
  instalados, samples y estado ejecutable. Nunca instala ni modifica hooks.

## Contratos de higiene

- `tracked-ignored` lista archivos trackeados que coinciden con `.gitignore`;
  una lista vacía es éxito.
- `ignore <ruta>...` explica la regla coincidente. Las rutas tras `--` son
  literales.
- `large` lista archivos trackeados por encima del umbral (512 KiB por defecto,
  límite 20).
- `binary` detecta archivos binarios trackeados por extensión y sniffing de
  contenido (límite 50).
- Ninguno de estos comandos lee secretos ni sube contenido de archivos.

## Contratos de workspace

- `worktrees` lista worktrees, rama/commit, estado bare/detached y
  lock/prunable. Nunca crea, bloquea ni elimina worktrees.
- `submodules` informa ruta, commit y estado de inicialización (initialized,
  uninitialized, modified, conflict) offline. Nunca ejecuta `submodule update`.

## Contrato remoto

- `repo <owner/repo|url>` acepta `owner/repo`, `https://github.com/owner/repo`
  y `git@github.com:owner/repo.git`.
- Hace una consulta acotada y de solo lectura a
  `api.github.com/repos/{owner}/{repo}` más una consulta opcional a `/languages`.
- Nunca escribe el repositorio, nunca llama a `git fetch` y nunca sube contenido
  del repositorio.
- `GH_TOKEN` o `GITHUB_TOKEN` es opcional y solo amplía el límite de la API.
- Los fallos HTTP y de JSON son errores de comando; si falta `/languages`, la
  lista de lenguajes queda vacía.
- La salida de texto muestra el lenguaje predominante (la primera entrada de
  `/languages`) con arte de medios bloques embebido en
  `remote/repo/logos/*.txt`. Los lenguajes desconocidos usan un logo de respaldo
  y no agregan consultas de red.
- `--no-logo` oculta el logo, `--glyphs` (por defecto) antepone glifos Nerd Font,
  `--no-glyphs` los desactiva, `--gap N` define el espacio extra tras el logo y
  `--width N` el ancho disponible. Se
  admiten las variables equivalentes `XFETCH_GIT_LOGO`, `XFETCH_GIT_GLYPHS`,
  `XFETCH_GIT_GAP` y `XFETCH_GIT_WIDTH`. `--json` ignora las opciones de diseño.

## Errores y semántica de salida

- `0`: éxito, incluidos resultados vacíos.
- `2`: error de uso/validación, referencia inválida, límite inválido, mensaje
  de commit que no valida o chequeo `release` fallido.
- Los fallos fatales de Git se devuelven como error de comando con diagnóstico;
  la capa no intenta recuperación ni escrituras al repositorio.

## Límites

- `dev` es dueño de las comprobaciones de proyecto/build/review/versiones; `git`
  posee la inspección Git, incluida la limpieza y los tags de release.
- `security` es dueño de hashing, informes firmados, inventario y metadatos de
  archivos; `git` no debe leer secretos ni reportar metadatos de seguridad.
- Excepto la consulta explícita `repo` a GitHub, la capa nunca usa la red, así
  que los datos de remotos son solo los que ya contiene el repositorio local.
