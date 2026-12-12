# Solución de problemas de git

## `unknown command or layer 'git'`

La ruta de catálogo de este repositorio aún no está publicada. Instálala
explícitamente:

```bash
xfetch layer install git --repo https://github.com/xfetch-layers/git.git
xfetch layer list
```

Para un checkout local:

```bash
xfetch layer install .
```

## `fatal: not a git repository`

`status` y otros comandos necesitan un worktree Git. Ejecuta xfetch dentro del
repositorio o haz que el `cwd` del `LayerRequest` apunte a él. Los comandos que
no pueden ejecutarse fuera de un repositorio informan un resultado vacío en
lugar de modificar nada.

## Un flag global no lo aplica la capa

Los flags globales van antes del nombre de la capa; los del comando van después:

```bash
xfetch --json git branch     # salida JSON global
xfetch git branch --json     # salida JSON del comando
```

## `since` falla con una referencia inválida

El default es el último tag y luego `HEAD~10`. Pasa una referencia válida:

```bash
xfetch git since v0.1.0
xfetch git since HEAD~5 --json
```

Una referencia inválida sale con `2` y un diagnóstico.

## `changelog` está vacío o agrupa commits en `other`

Sin `--since`, el comando usa el último tag y luego todo el historial. Solo los
tipos convencionales (`feat`, `fix`, `docs`, `style`, `refactor`, `perf`,
`test`, `build`, `ci`, `chore`, `revert`) tienen grupo propio; el resto va a
`other`. Si no hay commits en el rango, el resultado es vacío.

## `commit` rechaza un mensaje válido

Por defecto se aplican Conventional Commits. Usa un tipo/scope válido o
desactiva las reglas extra con `--free`:

```bash
xfetch git commit "feat(git): add branch markers"
xfetch git commit "updated notes" --free
```

Los mensajes inválidos salen con `2` y listan los errores con `--json`.

## `hooks` no muestra hooks instalados

El comando informa el directorio de hooks del repositorio y `core.hooksPath`. Un
repositorio nuevo normalmente solo tiene archivos `.sample`; se muestran como
`sample`, no instalados. La capa nunca instala hooks.

## `tracked-ignored` o `ignore` no devuelve nada

`tracked-ignored` lista archivos trackeados *y* que coinciden con `.gitignore`.
`ignore` explica la regla que coincide con una ruta; usa `--` para rutas que
empiezan por guion:

```bash
xfetch git ignore -- -generated/file
```

Un resultado vacío es éxito.

## `large` o `binary` no encuentra archivos

`large` usa por defecto 20 archivos por encima de 512 KiB; cambia el umbral o el
límite:

```bash
xfetch git large --threshold 64 --limit 100
xfetch git binary --limit 100
```

`binary` usa extensión y sniffing de contenido; un archivo puede quedar incluido
u omitido según esas heurísticas.

## Worktrees y submódulos parecen incompletos

Ambos comandos son offline y de solo lectura. `worktrees` informa estado
lock/prunable y detached sin cambiarlo; `submodules` informa estado initialized,
uninitialized, modified o conflict sin ejecutar `submodule update`. Ejecuta el
comando Git correspondiente si necesitas reparar el checkout.

## Campos JSON en `null` o texto `none`

La falta de upstream o de datos disponibles es `null` en JSON y `none` en texto.
No es un error. Revisa el estado del repositorio y la configuración del upstream.

## La salida está limitada

Las listas largas están acotadas intencionalmente. Aumenta el límite donde
exista (`large`, `binary`, `diffstat`, `contributors`) o reduce el rango con
`since`/`changelog`.

## Una instalación desde catálogo usa código antiguo

Los catálogos compilan el contenido commiteado del repositorio. Commitea y sube,
o prueba el árbol de trabajo con:

```bash
xfetch layer install .
```

`XFETCH_LAYER_REPO` y `XFETCH_LAYER_INDEX` pueden apuntar a un fork o a un
catálogo local para pruebas.

## Windows y rutas

Git debe estar en `PATH`, y las rutas con espacios deben ir entrecomilladas. La
capa devuelve rutas nativas y no las reescribe. Para comandos con rutas que
empiezan por guion, usa `--` antes de la lista de rutas.

## Logs y diagnóstico

Ejecuta con diagnóstico del core antes del nombre de la capa:

```bash
xfetch --log-level debug git status
xfetch --verbose git branch --json
```

Captura stderr por separado al reportar un bug. No incluyas secretos ni datos
privados del repositorio en los issues.

## Documentos relacionados

- [Uso](02-uso.md)
- [Contratos de comandos](03-contratos-de-comandos.md)
- [Pruebas](05-pruebas.md)
- [Publicación](06-publicacion.md)
