# Visión general de la capa git

`xfetch-layers/git` publica una capa nativa instalable de xfetch llamada `git`.
Añade comandos de inspección de repositorios bajo el comando de nivel superior:

```bash
xfetch git
xfetch git status
xfetch git branch --json
xfetch git changelog --since v0.1.0
```

Instálala por nombre desde el catálogo de enrutamiento:

```bash
xfetch layer install git
```

## Grupos de comandos

| Grupo | Comandos | Propósito |
| --- | --- | --- |
| Estado | `status`, `branch`, `tags`, `release`, `conflicts` | Contexto del repositorio, ramas, tags, preparación de release y conflictos |
| Historial | `since`, `stash`, `changelog`, `diffstat`, `contributors` | Historial local, archivos cambiados, autores y borrador de changelog |
| Workflow | `commit`, `hooks` | Validación de mensajes de commit y estado de hooks |
| Higiene | `tracked-ignored`, `ignore`, `large`, `binary` | Reglas de ignore, archivos trackeados y binarios/grandes |
| Workspace | `worktrees`, `submodules` | Worktrees y estado de submódulos |
| Remoto | `repo` | Metadatos de GitHub de solo lectura con el logo de bloques del lenguaje predominante |

Todos los comandos aceptan `--json`. La capa es de solo lectura: nunca hace
commits, instala hooks, hace fetch de remotos git, hace checkout de worktrees ni
imprime diffs. Todos los comandos son offline excepto `repo`, que hace una
consulta de solo lectura a `api.github.com`.

## Requisitos

- xfetch 1.0.5 o superior.
- Git instalado y disponible en `PATH`.
- Un binario nativo `xfetch-layer-git` instalado en
  `~/.config/xfetch/layers/` (o descubierto mediante `XFETCH_LAYER_DEV_DIR` o
  `PATH`).
- Ejecútala dentro de un worktree Git para los comandos que necesitan
  repositorio. Los comandos que no pueden ejecutarse informan un resultado
  vacío en lugar de modificar nada.

## Inicio rápido

```bash
xfetch git --short
xfetch git branch --json
xfetch git tags
xfetch git release 0.2.0
xfetch git since v0.1.0
xfetch git changelog --since v0.1.0
xfetch git large --limit 10 --threshold 256
xfetch git ignore target/debug
xfetch git repo rust-lang/rust
```

Cada comando tiene su propia ayuda:

```bash
xfetch git --help
xfetch git since --help
xfetch git commit --help
```

## Alcance y límites

- `git` inspecciona estado, historial e higiene del repositorio. No compila,
  prueba ni audita el proyecto; eso corresponde a la capa `dev`.
- No hashea archivos, firma informes ni recoge inventarios de seguridad; eso
  corresponde a la capa `security`.
- Nunca lee secretos, imprime diffs ni modifica el índice, commits, tags, hooks
  o worktrees.
- No usa la red excepto `repo`, una consulta de solo lectura a la API de GitHub
  para metadatos del repositorio.
- Los logos de lenguaje son arte de bloques embebido en `remote/repo/logos/`; no
  se descargan imágenes en tiempo de ejecución.
- La salida está acotada y las listas largas tienen límite. La falta de upstream
  es `none` en texto y `null` en JSON.

## Mapa de documentación

- [Uso](02-uso.md)
- [Contratos de comandos](03-contratos-de-comandos.md)
- [Desarrollo](04-desarrollo.md)
- [Pruebas](05-pruebas.md)
- [Publicación](06-publicacion.md)
- [Solución de problemas](07-solucion-de-problemas.md)
- [Estructura de la capa](estructura.md)
- [Referencia de la feature](features/git.md)
