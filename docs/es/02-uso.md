# Uso de la capa git

Esta página lista todos los comandos, opciones y modos de salida que expone la
capa `git`. Los comandos corren localmente desde el directorio de trabajo del
`LayerRequest`:

```bash
xfetch git [comando] [opciones]
```

Para la morfología completa de cada comando (argumentos, opciones, valores por
defecto, salida y contratos JSON), ver la referencia de la feature:
[feature git](features/git.md).

## Convenciones

- `xfetch git --help` muestra la lista de comandos; `xfetch git <comando>
  --help` muestra la ayuda del comando.
- Todos los comandos aceptan `--json`.
- Los flags globales de xfetch van antes del nombre de la capa; los flags del
  comando van después:
  `xfetch --json git branch` es JSON global, mientras que `xfetch git branch
  --json` es la salida JSON del comando.
- Las rutas se resuelven contra el directorio de trabajo del `LayerRequest` (el
  directorio donde se invocó xfetch).
- La salida legible va a stdout; los diagnósticos van a stderr.
- El código de salida `0` significa éxito; `2` significa argumentos inválidos o
  errores de validación.
- La falta de upstream es `none` en texto y `null` en JSON.
- La capa es de solo lectura. Nunca modifica el repositorio, instala hooks, hace
  fetch de remotos git ni imprime diffs. Todos los comandos son offline excepto
  `repo`, que hace una consulta de solo lectura a `api.github.com`.

## Índice de comandos

```text
xfetch git [status] [--json|--short]
xfetch git branch [--json]
xfetch git tags [--json]
xfetch git release <version> [--json]
xfetch git conflicts [--json]
xfetch git since [<ref>] [--json]
xfetch git stash [--json]
xfetch git changelog [--since <ref>] [--json]
xfetch git diffstat [<ref>] [--limit <N>] [--json]
xfetch git contributors [--since <ref>] [--limit <N>] [--json]
xfetch git commit <mensaje> [--free] [--json]
xfetch git hooks [--json]
xfetch git tracked-ignored [--json]
xfetch git ignore <ruta>... [--json] [--]
xfetch git large [--limit <N>] [--threshold <KiB>] [--json]
xfetch git binary [--limit <N>] [--json]
xfetch git worktrees [--json]
xfetch git submodules [--json]
xfetch git repo <owner/repo|url> [--json]
```

## status

```bash
xfetch git
xfetch git status
xfetch git status --short
xfetch git status --json
```

Muestra repositorio, raíz, rama, commit y subject, contadores de estado,
upstream y ahead/behind.

- `--short` imprime una línea: `repo@branch commit* upstream +ahead -behind`.
- `--json` devuelve `repo`, `root`, `branch`, `commit`, `subject`, `dirty`,
  `staged`, `modified`, `untracked`, `conflicted`, `upstream`, `ahead` y
  `behind`.
- Falla fuera de un repositorio Git.

## branch

```bash
xfetch git branch
xfetch git branch --json
```

Lista ramas locales con upstream, ahead/behind, merged, stale y metadatos del
último commit. Claves JSON: `current`, `default`, `count`, `branches[]`
(`name`, `current`, `default`, `upstream`, `ahead`, `behind`, `merged`,
`stale`, `last_commit_unix`).

## tags

```bash
xfetch git tags
xfetch git tags --json
```

Lista tags, el último tag y commits desde él. Claves JSON: `count`, `latest`,
`commits_since_latest`, `tags[]` (`name`, `commit`, `created_unix`, `semver`).

## release

```bash
xfetch git release 0.2.0
xfetch git release 0.2.0 --json
```

Comprueba si el worktree está limpio y si existe el tag de release
(`v<version>` o `<version>`). Claves JSON: `version`, `valid`, `clean`, `tag`
(el nombre del tag encontrado o `null`), `checks[]` (`check`, `status`,
`detail`). Sale con `0` cuando está limpio y etiquetado, `2` en caso contrario.

## conflicts

```bash
xfetch git conflicts
xfetch git conflicts --json
```

Lista archivos con conflictos de merge sin resolver. Claves JSON: `count`,
`files[]`.

## since

```bash
xfetch git since
xfetch git since v0.1.0
xfetch git since main --json
```

Resume commits, archivos cambiados y autores desde una referencia. La
referencia por defecto es el último tag, luego `HEAD~10` si esa revisión existe
y, si no, el commit raíz.

Claves JSON: `from`, `range`, `commits`, `files_changed`, `authors[]`.

## stash

```bash
xfetch git stash
xfetch git stash --json
```

Lista entradas de stash sin imprimir diffs. Claves JSON: `count`, `entries[]`
(`ref`, `message`, `date`).

## changelog

```bash
xfetch git changelog
xfetch git changelog --since v0.1.0
xfetch git changelog --since v0.1.0 --json
```

Genera un borrador de changelog desde commits convencionales, agrupado por tipo.
Sin `--since`, usa el último tag y luego todo el historial. Claves JSON: `from`,
`range`, `commits`, `groups` (`feat`, `fix`, `docs`, `style`, `refactor`,
`perf`, `test`, `build`, `ci`, `chore`, `revert`, `other`).

## diffstat

```bash
xfetch git diffstat
xfetch git diffstat v0.1.0
xfetch git diffstat v0.1.0 --limit 50 --json
```

Informa archivos cambiados, adiciones, eliminaciones y conteos binarios desde
una referencia o el árbol de trabajo. `--limit` limita la lista de archivos.
Claves JSON: `range`, `files_changed`, `additions`, `deletions`, `binary`,
`files[]` (`path`, `additions`, `deletions`, `binary`).

## contributors

```bash
xfetch git contributors
xfetch git contributors --since v0.1.0
xfetch git contributors --since v0.1.0 --limit 10 --json
```

Lista los autores principales por número de commits. Claves JSON: `range`,
`count`, `authors[]` (`author`, `commits`).

## commit

```bash
xfetch git commit "feat: add git layer"
xfetch git commit "updated docs" --free
xfetch git commit "feat: add git layer" --json
```

Valida un mensaje de commit. Por defecto aplica Conventional Commits (tipo,
scope opcional, descripción, longitud y sin punto final); `--free` solo
comprueba las reglas estructurales. Los mensajes inválidos salen con `2`. Claves
JSON: `valid`, `message`, `errors[]`.

## hooks

```bash
xfetch git hooks
xfetch git hooks --json
```

Lista hooks de Git, su estado de instalación y permisos, incluido
`core.hooksPath`. Claves JSON: `hooks_dir`, `custom_hooks_path`, `installed`,
`available`, `hooks[]` (`name`, `installed`, `executable`, `sample`).

## tracked-ignored

```bash
xfetch git tracked-ignored
xfetch git tracked-ignored --json
```

Lista archivos trackeados que también coinciden con `.gitignore`. Claves JSON:
`count`, `files[]`.

## ignore

```bash
xfetch git ignore target/debug
xfetch git ignore src/generated --json
xfetch git ignore -- -leading-dash
```

Explica qué regla de `.gitignore` coincide con cada ruta. Usa `--` antes de
rutas que empiezan por guion. Claves JSON: `checked`, `ignored`, `entries[]`
(`path`, `ignored`, `rule`).

## large

```bash
xfetch git large
xfetch git large --limit 10 --threshold 256
xfetch git large --json
```

Lista los archivos trackeados más grandes por encima de un umbral. Defaults:
`--limit 20`, `--threshold 512` KiB. Claves JSON: `tracked_files`,
`threshold_bytes`, `total_bytes`, `files[]` (`path`, `size_bytes`).

## binary

```bash
xfetch git binary
xfetch git binary --limit 10
xfetch git binary --json
```

Detecta archivos binarios trackeados por extensión y sniffing de contenido.
`--limit` por defecto 50. Claves JSON: `count`, `scanned`, `files[]` (`path`,
`size_bytes`).

## worktrees

```bash
xfetch git worktrees
xfetch git worktrees --json
```

Lista worktrees, ramas, commits y estado. Claves JSON: `count`, `worktrees[]`
(`path`, `head`, `branch`, `bare`, `detached`, `locked`, `lock_reason`,
`prunable`).

## submodules

```bash
xfetch git submodules
xfetch git submodules --json
```

Lista submódulos, commits y estado de inicialización, offline. Claves JSON:
`count`, `submodules[]` (`path`, `commit`, `state`, `describe`).

## repo

```bash
xfetch git repo rust-lang/rust
xfetch git repo https://github.com/rust-lang/rust
xfetch git repo git@github.com:rust-lang/rust.git --json
xfetch git repo golang/go --no-logo
xfetch git repo python/cpython --glyphs
```

Muestra metadatos del repositorio desde la API de GitHub con el logo de bloques
del lenguaje predominante junto a la información. Es el único comando que usa la
red; hace una única consulta HTTPS de solo lectura a `api.github.com`. Definí
`GH_TOKEN` o `GITHUB_TOKEN` para ampliar el límite de peticiones de la API.

```text
       ▄▄█▄██▄█▄▄                     repo: rust-lang/rust
    ▄██████████████▄                  author: rust-lang
  ▄███▀▀   ▀▀   ▀▀███▄                languages: Rust, HTML, Shell, C, JavaSc...
 ▄███████████████▄ ███▄               stars: 122662
▄██▀█▀████▀▀▀▀████ █▀██▄              forks: 16550
▄██▀▀ ███████████▀ ▀▀██▄              watchers: 1578
▀██▄  ████▀▀▀████▄  ███▀              open issues: 12725
▀███████████  █████████▀              license: Apache-2.0
 ▀████▀▀▀▀▀▀  ▀▀▀▀████▀               updated: 2026-12-14T12:47:21Z
  ▀███▀█        █▀███▀                url: https://github.com/rust-lang/rust
    ▀██████▄▄██████▀                  description: Empowering everyone to bui...
       ▀▀█▀██▀█▀▀
```

Opciones de diseño:

- `--no-logo` (o `XFETCH_GIT_LOGO=off`) imprime solo la columna de información;
  `--logo` (por defecto) muestra el logo.
- `--glyphs` (o `XFETCH_GIT_GLYPHS=on`) antepone un glifo Nerd Font a cada línea.
  Está activado por defecto; usá `--no-glyphs` (o `XFETCH_GIT_GLYPHS=off`) si tu
  fuente no tiene los glifos.
- `--gap N` (o `XFETCH_GIT_GAP=N`) define el espacio extra tras el logo; por
  defecto es 12, igual que el diseño del núcleo de xfetch.
- `--width N` (o `XFETCH_GIT_WIDTH=N`) define el ancho disponible. Sin él se usa
  `COLUMNS` y luego 80. En terminales angostas el espacio se reduce antes de
  truncar la información.

El ejemplo omite los glifos Nerd Font para facilitar la lectura; están activados
por defecto.

El arte usa medios bloques Unicode (`█`, `▀`, `▄`) y se genera a partir del logo
vectorial oficial de cada lenguaje. Vive en
`src/features/git/remote/repo/logos/*.txt` y se compila dentro del binario; no
agrega consultas de red. Los lenguajes desconocidos usan un grafo git genérico.

Claves JSON: `repo`, `author`, `languages[]`, `stars`, `forks`, `watchers`,
`open_issues`, `license`, `updated`, `url`, `description`.

## Defaults y límites

| Comando | Default |
| --- | --- |
| `release` | Requiere `<version>`; acepta tag `v<version>` o `<version>` |
| `since` | Último tag, luego `HEAD~10` si existe, si no el commit raíz |
| `changelog` | Último tag, luego todo el historial |
| `diffstat` | `HEAD` o el árbol de trabajo |
| `contributors` | Top 20 autores |
| `large` | 20 archivos por encima de 512 KiB |
| `binary` | 50 coincidencias |
| `commit` | Conventional Commits (usa `--free` para solo estructura) |

La salida está acotada; las listas largas tienen límite. Los errores de
validación salen con `2`.

## Salida JSON

Todos los comandos emiten un objeto JSON con claves estables. Ejemplo:

```json
{
  "repo": "xfetch-layers/git",
  "branch": "main",
  "commit": "abc1234",
  "dirty": false,
  "upstream": "origin/main",
  "ahead": 0,
  "behind": 0
}
```

Los diagnósticos van a stderr, así que el stdout JSON se puede pipear a `jq`.

## Documentos relacionados

- [Visión general](01-vision-general.md)
- [Contratos de comandos](03-contratos-de-comandos.md)
- [Estructura de la capa](estructura.md)
- [Solución de problemas](07-solucion-de-problemas.md)
- [Referencia de la feature](features/git.md)
