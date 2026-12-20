# feature git

[English](../../en/features/git.md)

Estado, historial e higiene del repositorio para el proyecto actual. La capa
expone un único slice de feature bajo `src/features/git/` con todos los
comandos bajo `xfetch git`.

## Morfología de comandos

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
xfetch git commit <mensaje>... [--free] [--json]
xfetch git hooks [--json]
xfetch git tracked-ignored [--json]
xfetch git ignore [--json] [--] <ruta>...
xfetch git large [--limit <N>] [--threshold <KiB>] [--json]
xfetch git binary [--limit <N>] [--json]
xfetch git worktrees [--json]
xfetch git submodules [--json]
xfetch git repo <owner/repo|url> [--json] [--logo|--no-logo] [--glyphs|--no-glyphs] [--gap <N>] [--width <N>]
```

Dispatch:

- Sin subcomando se ejecuta `status`.
- Si el primer argumento empieza con `-`, se reenvía a `status`, por lo que
  `xfetch git --json` y `xfetch git --short` funcionan.
- `xfetch git --help` (o `-h`, `help`) muestra la ayuda de la feature.
- `xfetch git <comando> --help` muestra la ayuda del comando.
- Todos los comandos aceptan `--json` y `-h`/`--help`.
- Los comandos con opciones numéricas aceptan también su forma
  `--flag=valor` cuando se documenta abajo (`--since=`, `--limit=`,
  `--threshold=`, `--gap=`, `--width=`).
- Opciones desconocidas, posicionales extra y números inválidos salen con `2`.

## Comportamiento común

- `git` se ejecuta localmente desde el directorio de trabajo del `LayerRequest`
  (`cwd`).
- Todos los comandos son de solo lectura: sin commits, instalación de hooks,
  fetches, checkouts, diffs impresos ni escrituras al repositorio.
- Todos los comandos son offline excepto `repo`, que hace consultas de solo
  lectura a la API de GitHub.
- Los resultados van a stdout; los diagnósticos a stderr.
- El código `0` es éxito (incluidos resultados vacíos); `2` es uso inválido o
  fallo de validación.
- La falta de upstream o de datos disponibles es `none` en texto y `null` en
  JSON.
- La salida está acotada; las listas largas tienen límites documentados por
  comando.

## `status`

```text
xfetch git [status] [--json|--short]
```

Muestra el contexto del repositorio para el árbol de trabajo actual.

| Opción | Comportamiento |
| --- | --- |
| `--short` | Resumen de una línea: `repo@branch commit* upstream +ahead -behind`; `*` marca árbol sucio y la parte de upstream se omite si no hay |
| `--json` | Objeto JSON |
| `-h`, `--help` | Ayuda del comando |

Comportamiento: resuelve la raíz con `git rev-parse --show-toplevel`, el nombre
del repo desde el directorio raíz, la rama con `git rev-parse --abbrev-ref HEAD`
(fallback `HEAD`), el último commit y subject con `git log -1`, los contadores
de estado con `git status --porcelain=v1`, el upstream con `git rev-parse
--abbrev-ref --symbolic-full-name @{u}` y ahead/behind con `git rev-list
--left-right --count HEAD...<upstream>`. Sin upstream: `upstream: null`,
`ahead: 0`, `behind: 0`. Falla con salida `2` fuera de un repositorio Git.

Salida de texto:

```text
repo: xfetch-layers/git
root: /path/to/git
branch: dev
commit: 1a2b3c4 subject line
status: clean
upstream: origin/dev (ahead 0, behind 0)
```

Formato sucio: `dirty (staged N, modified N, untracked N, conflicts N)`.
`upstream` muestra `none` cuando falta.

Claves JSON: `repo`, `root`, `branch`, `commit`, `subject`, `dirty`, `staged`,
`modified`, `untracked`, `conflicted`, `upstream`, `ahead`, `behind`.

```json
{
  "repo": "git",
  "root": "/path/to/git",
  "branch": "dev",
  "commit": "1a2b3c4",
  "subject": "subject line",
  "dirty": false,
  "staged": 0,
  "modified": 0,
  "untracked": 0,
  "conflicted": 0,
  "upstream": "origin/dev",
  "ahead": 0,
  "behind": 0
}
```

## `branch`

```text
xfetch git branch [--json]
```

Lista ramas locales con upstream, ahead/behind, merged y marcadores stale.

Opciones: `--json`, `-h`/`--help`. Requiere repositorio Git. Se listan hasta
200 ramas locales de `refs/heads`. La rama por defecto sale de
`refs/remotes/origin/HEAD`, luego `main`, luego `master`, luego la rama actual.
`merged` se calcula contra la rama por defecto. `stale` es true para ramas que
no son la actual ni la default y cuyo último commit tiene más de 30 días.
`upstream` es `null` cuando falta. Ahead/behind se calculan solo si existe
upstream.

La salida de texto imprime `current:`, `default:` y filas
`nombre marcadores +ahead -behind`; los marcadores son `*` actual, `m` merged,
`s` stale. Sin ramas locales imprime `no local branches`.

Claves JSON: `current`, `default`, `count`, `branches[]` (`name`, `current`,
`default`, `upstream`, `ahead`, `behind`, `merged`, `stale`,
`last_commit_unix`).

## `tags`

```text
xfetch git tags [--json]
```

Lista tags ordenados por fecha de creación más reciente (hasta 500), el último
tag y los commits desde él. Requiere repositorio Git. `semver` marca los tags
aceptados por la comprobación semver de la capa. `commits_since_latest` cuenta
`<latest>..HEAD`, o `HEAD` si no hay tags; es `null` si no se puede calcular.

La salida de texto es `no tags` cuando está vacío; si no, `tags:`, `latest:`,
`commits since latest:` y filas con nombre de tag y `semver`/`other`.

Claves JSON: `count`, `latest`, `commits_since_latest`, `tags[]` (`name`,
`commit`, `created_unix`, `semver`).

## `release`

```text
xfetch git release <version> [--json]
```

Comprueba la preparación Git del release para una versión. Requiere
exactamente un argumento de versión no vacío; versión faltante o vacía,
versiones extra u opciones desconocidas salen con `2`. Requiere repositorio Git.

Comprobaciones:

- `git clean`: `git status --porcelain` está vacío (`ok` / `clean`) o tiene
  salida (`warn` / `uncommitted changes`);
- `git tag`: existe el tag `v<version>` o `<version>` (`ok` / `tag exists`) o
  no existe ninguno (`warn` / `tag missing`). El primer tag existente se
  informa en `tag`; si no hay, `null`.

`valid` es true solo si pasan ambas comprobaciones. Sale con `0` si es válido y
`2` en caso contrario. El comando nunca crea tags ni modifica el repositorio.

Salida de texto:

```text
version: 0.2.0
valid: yes

[ok] git clean  clean
[ok] git tag    tag exists
```

Claves JSON: `version`, `valid`, `clean`, `tag`, `checks[]` (`check`, `status`,
`detail`).

## `conflicts`

```text
xfetch git conflicts [--json]
```

Lista archivos con conflictos de merge sin resolver usando `git diff --name-only
--diff-filter=U -z`, con tope de 500 rutas. Requiere repositorio Git. Un
resultado vacío es éxito.

Salida de texto: `no conflicts` o `conflicts: N` seguido de una ruta por línea.

Claves JSON: `count`, `files[]`.

## `since`

```text
xfetch git since [<ref>] [--json]
```

Resume commits, archivos cambiados y autores desde una referencia. Opciones:
`--json`, `-h`/`--help`; como máximo una referencia posicional. Requiere
repositorio Git. La referencia por defecto es el último tag, luego `HEAD~10` si
esa revisión existe y, si no, el commit raíz. El rango es `<ref>..HEAD`. Una
referencia inválida sale con `2`. `commits` sale
de `git rev-list --count`, `files_changed` cuenta `git diff --name-only` y
`authors` lista hasta 20 entradas de `git shortlog -sn`.

Salida de texto: `range:`, `commits:`, `files changed:` y `authors: none` o la
lista `authors:` con cantidad de commits y nombre de autor.

Claves JSON: `from`, `range`, `commits`, `files_changed`, `authors[]`
(`commits`, `author`).

## `stash`

```text
xfetch git stash [--json]
```

Lista entradas de stash sin imprimir diffs usando `git stash list`. Requiere
repositorio Git. Cada entrada tiene ref (`stash@{n}`), mensaje y fecha relativa.
Un resultado vacío o una lista de stash no disponible es éxito.

Salida de texto: `no stashes` o `stashes: N` seguido de filas
`ref  mensaje  (fecha)`.

Claves JSON: `count`, `entries[]` (`ref`, `message`, `date`).

## `changelog`

```text
xfetch git changelog [--since <ref>] [--json]
```

Genera un borrador de changelog desde commits convencionales. Opciones:
`--since <ref>`, `--since=<ref>`, `--json`, `-h`/`--help`. También se acepta una
referencia posicional como `--since`. Requiere repositorio Git. Sin referencia
se usa el último tag; si no hay tag, se usa todo el historial (rango `HEAD`). Se
leen como máximo 500 commits de `git log <rango> -n 500`. Los commits se agrupan
por tipo del subject: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`,
`test`, `build`, `ci`, `chore`, `revert`, y `other` para el resto.

La salida de texto empieza con `# Changelog draft`, una línea `Range:` con el
total de commits y una sección Markdown por grupo no vacío con viñetas
`- subject (author, hash)`. Sin commits informa `No commits in range.`.

Claves JSON: `from` (referencia o `null`), `range`, `commits`, `groups` (objeto
por tipo de commit; cada elemento del arreglo tiene `hash`, `subject`, `author`).

## `diffstat`

```text
xfetch git diffstat [<ref>] [--limit <N>] [--json]
```

Resume archivos y líneas cambiadas. Opciones: `--limit <N>` o `--limit=N`
(por defecto `20`, acotado a `1..=500`), `--json`, `-h`/`--help`, y como máximo
una referencia posicional. Requiere repositorio Git.

Con referencia, el rango es `<ref>..HEAD`. Sin referencia compara el árbol de
trabajo contra `HEAD` (`working tree vs HEAD`), o contra el árbol vacío si
`HEAD` no existe (`working tree`). Usa `git diff --numstat --no-renames -z`,
acota los registros parseados a 5000, ordena los archivos por total de líneas
cambiadas descendente y muestra los primeros `--limit`. Las entradas binarias
tienen `additions`/`deletions: null` y `binary: true`. Límites o referencias
inválidas salen con `2`.

La salida de texto imprime `range:`, `files changed:`, `additions:`,
`deletions:`, `binary:` y `no changed files` o filas con adiciones,
eliminaciones y ruta (o `binary` para binarios).

Claves JSON: `range`, `files_changed`, `additions`, `deletions`, `binary`,
`files[]` (`path`, `additions`, `deletions`, `binary`).

## `contributors`

```text
xfetch git contributors [--since <ref>] [--limit <N>] [--json]
```

Lista autores principales por cantidad de commits. Opciones: `--since <ref>` o
`--since=<ref>`, `--limit <N>` o `--limit=N` (por defecto `20`, acotado a
`1..=500`), `--json`, `-h`/`--help`. No acepta posicionales. Requiere
repositorio Git. El rango es `<ref>..HEAD` con `--since`, si no `HEAD` (todo el
historial alcanzable). Usa `git shortlog -sn` y limita autores con `--limit`.

Salida de texto: `range:`, cantidad `authors:` y filas `commits  autor`.

Claves JSON: `range`, `count`, `authors[]` (`commits`, `author`).

## `commit`

```text
xfetch git commit <mensaje>... [--free] [--json]
```

Valida un mensaje de commit sin crear un commit. Las palabras posicionales se
unen con un espacio en el mensaje; se requiere al menos una. Opciones:
`--free`, `--json`, `-h`/`--help`. Los argumentos que empiezan con `-` se
rechazan como desconocidos salvo las opciones soportadas.

Reglas de validación: el subject (primera línea, recortada) debe ser no vacío,
de como máximo 72 caracteres y no terminar en punto. Por defecto también se
aplican Conventional Commits: `type(scope): description` (scope opcional), tipo
conocido entre `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`,
`build`, `ci`, `chore`, `revert`, descripción no vacía, scope no vacío y
alfanumérico en minúsculas más `-`, `_`, `.`, paréntesis balanceados. `--free`
solo comprueba reglas estructurales (subject presente, longitud y punto
final). Los mensajes inválidos o faltantes salen con `2`.

Salida de texto: `valid: <subject>` o `invalid commit message` seguido de
líneas `- <error>`.

Claves JSON: `valid`, `message` (primera línea), `errors[]`.

## `hooks`

```text
xfetch git hooks [--json]
```

Lista hooks de Git, estado de instalación y permisos. Requiere repositorio Git.
El directorio sale de `git rev-parse --git-path hooks`, resuelto contra el
directorio de trabajo del request; se lee `core.hooksPath` cuando está
configurado. Comprueba los nombres estándar (`applypatch-msg`, `pre-applypatch`,
`post-applypatch`, `pre-commit`, `pre-merge-commit`, `prepare-commit-msg`,
`commit-msg`, `post-commit`, `pre-rebase`, `post-checkout`, `post-merge`,
`pre-push`, `pre-receive`, `update`, `proc-receive`, `post-receive`,
`post-update`, `reference-transaction`, `push-to-checkout`, `pre-auto-gc`,
`post-rewrite`, `sendemail-validate`, `fsmonitor-watchman`,
`post-index-change`). Por hook: `installed` (el archivo existe), `executable`
(algún bit de ejecución en Unix; true para archivos existentes en no Unix) y
`sample` (existe `<nombre>.sample`). Nunca instala ni modifica hooks.

Salida de texto: `hooks dir:`, `installed: N/24`, `core.hooksPath:` opcional y
una fila de estado por hook (`installed`, `not executable`, `sample only`,
`missing`).

Claves JSON: `hooks_dir`, `custom_hooks_path`, `installed`, `available`,
`hooks[]` (`name`, `installed`, `executable`, `sample`).

## `tracked-ignored`

```text
xfetch git tracked-ignored [--json]
```

Lista archivos trackeados que también coinciden con `.gitignore` usando `git
ls-files -ci --exclude-standard`, con tope de 500 archivos. Requiere repositorio
Git. Un resultado vacío es éxito.

Salida de texto: `no tracked files match .gitignore` o
`tracked but ignored: N` seguido de una ruta por línea.

Claves JSON: `count`, `files[]`.

## `ignore`

```text
xfetch git ignore <ruta>... [--json] [--]
```

Explica qué regla de `.gitignore` coincide con cada ruta usando
`git check-ignore -v --non-matching -- <rutas>`. Requiere repositorio Git y al
menos una ruta; más de 100 rutas es error de uso. Usa `--` para detener el
parseo de opciones y tratar literalmente rutas que empiezan con `-`. Las
opciones van antes de `--`; se aceptan `--json` y `-h`/`--help`.

Cada entrada informa `ignored` y la `rule` coincidente (o `null` si no está
ignorada). La salida de texto imprime `checked: N  ignored: M` y por ruta
`ruta  ignored by regla` o `ruta  not ignored`. El comando igualmente sale con
éxito e `ignored: 0` cuando ninguna ruta coincide con una regla; el código de
salida `1` de `git check-ignore` se trata como una lista de coincidencias
vacía.

Claves JSON: `checked`, `ignored`, `entries[]` (`path`, `ignored`, `rule`).

## `large`

```text
xfetch git large [--limit <N>] [--threshold <KiB>] [--json]
```

Lista los archivos trackeados más grandes en o por encima de un umbral.
Opciones: `--limit <N>` o `--limit=N` (por defecto `20`), `--threshold <KiB>`
o `--threshold=<KiB>` (por defecto `512`), `--json`, `-h`/`--help`. Números
inválidos u opciones desconocidas salen con `2`. Requiere repositorio Git.

Los archivos trackeados salen de `git ls-files -z` (hasta 20 000 rutas). Se lee
el tamaño de cada archivo existente; `total_bytes` suma todos los tamaños
trackeados, los archivos con tamaño >= `threshold * 1024` se ordenan de mayor a
menor y se recortan a `--limit`. `threshold_bytes` es `threshold * 1024`.

Salida de texto: `no tracked files at or above N KiB (tracked, total)` o
cabecera con threshold/tracked/total y filas de tamaño legible y ruta.

Claves JSON: `tracked_files`, `threshold_bytes`, `total_bytes`, `files[]`
(`path`, `size_bytes`).

## `binary`

```text
xfetch git binary [--limit <N>] [--json]
```

Detecta archivos binarios trackeados por extensión y sniffing de contenido.
Opciones: `--limit <N>` o `--limit=N` (por defecto `50`), `--json`,
`-h`/`--help`. Límites inválidos u opciones desconocidas salen con `2`. Requiere
repositorio Git.

Escanea hasta 5000 archivos trackeados de `git ls-files -z`. Un archivo es
binario si su extensión es `png`, `jpg`, `jpeg`, `gif`, `pdf`, `zip`, `gz`,
`xz`, `zst`, `bz2`, `7z`, `exe`, `dll`, `so`, `dylib`, `wasm`, `class`, `jar`,
`ico`, `woff`, `woff2`, `ttf`, `otf`, `mp3`, `mp4`, `mov`, `webm`, o si los
primeros 8192 bytes contienen un byte NUL. Se detiene al juntar `--limit`
coincidencias. `scanned` es la cantidad de archivos trackeados considerados
(con tope 5000).

Salida de texto: `no tracked binary files found` o
`tracked binary files: N` seguido de filas de tamaño legible y ruta.

Claves JSON: `count`, `scanned`, `files[]` (`path`, `size_bytes`).

## `worktrees`

```text
xfetch git worktrees [--json]
```

Lista worktrees, ramas, commits y estado desde `git worktree list --porcelain
-z`, con tope de 100 entradas. Requiere repositorio Git. Campos: `path`, `head`
completo, `branch` (sin `refs/heads/`, `null` si está detached), `bare`,
`detached`, `locked`, `lock_reason`, `prunable`. Nunca crea, bloquea ni elimina
worktrees.

Salida de texto: `no worktrees` o `worktrees: N` seguido de filas con ruta,
rama (o `detached`), head corto y marcadores opcionales `[bare, locked,
prunable]`.

Claves JSON: `count`, `worktrees[]` (`path`, `head`, `branch`, `bare`,
`detached`, `locked`, `lock_reason`, `prunable`).

## `submodules`

```text
xfetch git submodules [--json]
```

Lista submódulos, commits y estado de inicialización offline usando `git
submodule status`, con tope de 500 entradas. Requiere repositorio Git. El primer
carácter de estado se mapea a `state`: espacio = `initialized`, `-` =
`uninitialized`, `+` = `modified`, `U` = `conflict`, cualquier otro =
`unknown`. `commit` es el commit del submódulo; `describe` es el
`(descripción)` final opcional. Nunca ejecuta `submodule update`.

Salida de texto: `no submodules` o `submodules: N` seguido de filas con ruta,
estado, commit corto y `(describe)` opcional.

Claves JSON: `count`, `submodules[]` (`path`, `commit`, `state`, `describe`).

## `repo`

```text
xfetch git repo <owner/repo|url> [options]
```

Muestra metadatos del repositorio de GitHub con el logo de bloques del lenguaje
predominante junto a la información. Es el único comando con red: hace una
consulta HTTPS de solo lectura a `api.github.com` para los metadatos y una
consulta opcional a `/languages`. Requiere exactamente un posicional de origen y
ningún otro posicional.

Orígenes aceptados: `owner/repo`, `https://github.com/owner/repo`,
`http://github.com/owner/repo`, `git@github.com:owner/repo.git` (se quita un
`.git` final opcional). Owner y repositorio deben ser no vacíos, no ser `.` ni
`..`, no empezar con `-` y contener solo letras ASCII, dígitos, `.`, `_` y `-`.

Opciones:

| Opción | Default | Comportamiento |
| --- | --- | --- |
| `--json` | off | Imprime el objeto JSON de metadatos; ignora opciones de layout y logo/glifos |
| `--logo` / `--no-logo` | logo on | Muestra u oculta la columna de arte de bloques del lenguaje |
| `--glyphs` / `--no-glyphs` | glifos on | Antepone glifos Nerd Font a las líneas de info |
| `--gap N`, `--gap=N` | `12` | Espacio extra tras el logo; máximo `40` |
| `--width N`, `--width=N` | `COLUMNS` u `80` | Ancho disponible; acotado a `40..=400` |
| `-h`, `--help` | | Muestra ayuda |

Las variables de entorno se usan cuando falta el flag correspondiente:
`XFETCH_GIT_LOGO` y `XFETCH_GIT_GLYPHS` aceptan `1`/`true`/`on`/`yes` o
`0`/`false`/`off`/`no` (sin distinguir mayúsculas); `XFETCH_GIT_GAP` y
`XFETCH_GIT_WIDTH` son enteros. Los flags sobreescriben las variables. Sin flag
ni variable de ancho se usa `COLUMNS` y luego `80`. En terminales angostas se
reduce el gap antes de truncar la info; la info tiene ancho mínimo de 12
columnas y los valores largos terminan en `...`.

Comportamiento HTTP: timeout de 5 segundos, hasta 5 redirecciones, cuerpo máximo
de 256 KiB, `Accept: application/vnd.github+json` y cabecera de versión de API.
`GH_TOKEN` (o `GITHUB_TOKEN`) opcional se envía como Bearer para ampliar el
límite de la API. Los fallos HTTP son errores de comando; HTTP 403 sugiere
configurar un token. Un fallo de `/languages` degrada a lista vacía. Los campos
faltantes usan `unknown` para texto, `none` para licencia/descripción y `0` para
números. Los lenguajes se ordenan por bytes descendente y luego nombre.

Salida de texto: logo de bloques opcional usando el lenguaje predominante
(embebido en `src/features/git/remote/repo/logos/*.txt`; lenguajes desconocidos
usan logo de respaldo y no agregan consultas), más líneas de info para `repo`,
`author`, `languages`, `stars`, `forks`, `watchers`, `open issues`, `license`,
`updated`, `url` y `description`. `--json` ignora logo/glifos/gap/width.

Claves JSON: `repo`, `author`, `languages[]`, `stars`, `forks`, `watchers`,
`open_issues`, `license`, `updated`, `url`, `description`.

## Defaults y límites

| Comando | Default o tope |
| --- | --- |
| `branch` | Hasta 200 ramas locales; stale tras 30 días |
| `tags` | Hasta 500 tags |
| `conflicts` | Hasta 500 rutas |
| `since` | Referencia: último tag, luego `HEAD~10` si existe, si no el commit raíz; autores máximo 20 |
| `stash` | Todas las entradas informadas (salida acotada) |
| `changelog` | Referencia: último tag, luego todo el historial; hasta 500 commits |
| `diffstat` | `--limit 20` (acotado `1..=500`); hasta 5000 registros parseados |
| `contributors` | `--limit 20` (acotado `1..=500`) |
| `commit` | Subject máximo 72 caracteres; sin punto final |
| `hooks` | 24 nombres estándar de hook |
| `tracked-ignored` | Hasta 500 archivos |
| `ignore` | 1..=100 rutas |
| `large` | `--limit 20`, `--threshold 512` KiB; hasta 20 000 archivos trackeados |
| `binary` | `--limit 50`; hasta 5000 archivos escaneados; primeros 8192 bytes |
| `worktrees` | Hasta 100 worktrees |
| `submodules` | Hasta 500 submódulos |
| `repo` | Timeout 5 s, 5 redirecciones, cuerpo 256 KiB; gap máx 40; ancho 40..=400 |

## Documentos relacionados

- [Visión general](../01-vision-general.md)
- [Uso](../02-uso.md)
- [Contratos de comandos](../03-contratos-de-comandos.md)
- [Estructura de la capa](../estructura.md)
- [git en inglés](../../en/features/git.md)
