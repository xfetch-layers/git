# Candidatas y límites

[Índice de estructura](../estructura.md) · [English version](../../en/structure/05-candidates-and-boundaries.md)

## Utilidades git candidatas

La primera tanda ya está implementada: `conflicts`, `diffstat`, `contributors`,
`ignore`, `worktrees` y `submodules`. Quedan estos agregados de solo lectura que
encajan en esta capa y no se solapan con `dev` ni `security`:

| Candidato | Comando | Notas |
| --- | --- | --- |
| Actividad | `xfetch git activity` | Conteo de commits por período del historial local. |
| Hotspots | `xfetch git hotspots` | Archivos modificados con más frecuencia. |
| LFS | `xfetch git lfs` | Archivos y punteros LFS, sin red. |
| Shallow | `xfetch git shallow` | Estado de clon shallow. |
| Sparse checkout | `xfetch git sparse` | Estado de sparse-checkout. |

## Límites de capas

- `git` inspecciona estado, historial e higiene del repositorio, incluida la
  limpieza y los tags de release. No compila, prueba ni audita el proyecto y no
  comprueba archivos de proyecto/versión; eso corresponde a la capa `dev`.
- La capa `security` posee inventario, hashing, firma, secretos, metadata de
  archivos y claves SSH. Esta capa no debe leer secretos ni reportar metadata de
  seguridad.
- La capa es de solo lectura: nunca commitea, instala hooks, hace fetch de
  remotos, hace checkout de worktrees, imprime diffs ni modifica el repositorio.
- Todos los comandos son offline excepto `repo`, que realiza una consulta
  acotada y de solo lectura a la API de GitHub para metadatos del repositorio
  (más una consulta opcional a `/languages`).
