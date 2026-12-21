# G3 — Estabilización de revisión nativa

**15 de diciembre de 2026 · G3 PENDING · SEC-G1-001 OPEN.**

Correcciones de los componentes nativos de G3-05a/b/c, G3-07a/b e I04. El [candidato de la validación local](G3-LOCAL-VALIDATION.md) conserva su identidad, las 124 pruebas principales y las cuatro optativas registradas.

## Componentes GPUI

| Contrato | Implementación reutilizada |
|---|---|
| IconButton | `native/theme.rs::icon_button` |
| Dropdown | Selectores existentes en `view/home.rs` y controles compartidos |
| SearchInput | Editor de sesión y búsqueda del Hub en `native/form.rs` y `view/home.rs` |
| ContextMenu | Menús de sesión y de shell en `view.rs` |
| TabBar | `Workspace::tabs` y acciones de pestaña en `view.rs` |
| SplitPane | `Layout::Split` del core, `Workspace::tree` y el divisor interactivo |
| TreeView | File Explorer y Changes con `uniform_list` |
| CodeView y DiffView | `workspace/review/document.rs`, con estilo de superficie, fuente y viewport compartidos |
| Modal | Overlay de formularios, Memory y diálogo Win32 de cierre |
| Toolbar | `Workspace::toolbar`, `view::control` y las acciones principales y secundarias de revisión |
| StatusBar | Franja inferior del workspace y registro de geometría existente |
| EmptyState | Mensajes contextuales del workspace y de revisión sobre componentes GPUI |
| ScrollArea | `uniform_list`, `UniformListScrollHandle` y scroll nativo de GPUI |

## Cambios

- Code Viewer usa filas de ancho completo y una superficie continua con gutter fijo. El visor conserva selección por líneas, copia, resaltado y lista virtualizada. El encabezado muestra la ruta por segmentos. Las filas conservan el límite de caracteres dibujados y la copia usa el texto original.
- Changes muestra una lista separada del diff, con ancho adaptable de 220–280 px lógicos cuando el pane tiene espacio suficiente. La fila completa abre el diff, con selección por grupo y ruta. El motor lee más allá de los primeros 128 archivos mediante lotes acotados. Sigue mostrando cobertura parcial por transformaciones, binarios y otros límites de lectura.
- Diff unificado usa ambos gutters y fondos de fila completos. El diff paralelo reparte el ancho entre columnas, alinea las filas en una sola lista vertical y conserva un desplazamiento horizontal por columna con gesto horizontal o Shift+rueda. El rango horizontal paralelo se estima a partir del texto acotado. La navegación entre hunks y el cambio de modo están en la barra principal. Las acciones secundarias se despliegan desde More actions.
- Al añadir una terminal debajo de un documento, el split comienza en 70/30. El ajuste manual sigue usando el divisor existente y el ratio persistido. Los cambios de vista usan el mismo documento y el mismo árbol de panes.
- Memory distingue Personal, Project y Module. Module path aparece al escoger el módulo o dentro de ese ámbito. Tab solo recorre los campos visibles. Se conserva el servicio SQLite con revisiones, CAS y confirmación de escritura.

## Evidencia y aceptación

La evidencia anterior muestra [Code Viewer](evidence/g3-local-validation/19-code-viewer.jpg), [Changes](evidence/g3-local-validation/20-git-changes.jpg), [diff unificado](evidence/g3-local-validation/21-diff-unified.jpg), [diff paralelo](evidence/g3-local-validation/22-diff-side-by-side.jpg), [workspace mixto](evidence/g3-local-validation/23-mixed-workspace.jpg), [aviso de cierre](evidence/g3-local-validation/24-close-warning.jpg), [layout restaurado](evidence/g3-local-validation/26-layout-restored.jpg) y [Memory](evidence/g3-local-validation/30-memory-module-unicode.jpg).

El [fixture reproducible](../../scripts/validation/windows/prepare-g3-review-fixture.ps1) genera un repositorio descartable con 3, 100 y 10.000 líneas, Unicode, una línea extensa y tres hunks unstaged en el mismo archivo que también aparece en staged. Se verificaron las tres cantidades de líneas y los tres hunks en Git.

Las capturas 01–17 corresponden al primer release de estabilización (A). Desde la 18 corresponden al corregido (B). Las comprobaciones interactivas adicionales de B se describen por separado. Los registros bajo `target/` son locales.

| Comprobación | Estado | Alcance |
|---|---|---|
| Datos de prueba | PASS | [Tamaños](../../target/g3-targeted-stabilization/fixture-lines.log), [estados](../../target/g3-targeted-stabilization/fixture-final.log) y [rangos de Git](../../target/g3-targeted-stabilization/git-hunks.txt). |
| Code Viewer en A | PASS | [3 líneas](evidence/g3-targeted-stabilization/01-code-small.jpg), [100 y desplazamiento horizontal](evidence/g3-targeted-stabilization/12-code-100-horizontal.jpg), [10.000 y desplazamiento vertical](evidence/g3-targeted-stabilization/04-code-10000-scroll.jpg). [Selección](evidence/g3-targeted-stabilization/02-code-selection.jpg) y [copia Unicode a Find](evidence/g3-targeted-stabilization/03-code-copy.jpg). |
| Tres cambios separados en A | FAIL | El [diff inicial](evidence/g3-targeted-stabilization/06-diff-unified.jpg) agrupaba los cambios en un único bloque. El encabezado de [Changes](evidence/g3-targeted-stabilization/05-git-changes.jpg) también perdía el texto de la rama. |
| Changes y diff corregido en B | PASS | [Rama y grupos](evidence/g3-targeted-stabilization/19-final-changes.jpg). Las dos entradas de medium.rs conservan identidad propia. El [unificado](evidence/g3-targeted-stabilization/20-final-unified-three-hunks.jpg) y el [paralelo](evidence/g3-targeted-stabilization/23-final-side-by-side.jpg) muestran los cambios separados. |
| Navegación en B | PASS | Con el divisor elevado, Next hunk llevó al bloque 87 y Previous hunk volvió al 47. [Vista del tercero tras scroll](evidence/g3-targeted-stabilization/22-final-scroll-third-hunk.jpg) y [retorno al primero](evidence/g3-targeted-stabilization/21-final-previous-hunk.jpg). Si el encabezado ya está visible, el viewport puede permanecer inmóvil. |
| Contexto y desplazamiento en A | PASS | [Acciones](evidence/g3-targeted-stabilization/08-diff-actions.jpg), [línea extensa](evidence/g3-targeted-stabilization/09-diff-long-line.jpg) y [desplazamiento de la columna izquierda](evidence/g3-targeted-stabilization/10-diff-independent-scroll.jpg). |
| Cobertura exhaustiva del worktree | BLOCKED | La prueba del archivo 129 cubre la lectura por lotes. Se conserva el aviso de cobertura parcial para los casos que el lector acotado puede omitir. |
| Mixed Workspace en A | PASS | [PowerShell junto al diff](evidence/g3-targeted-stabilization/11-mixed-70-30.jpg) y [cambio a código](evidence/g3-targeted-stabilization/12-code-100-horizontal.jpg). La terminal siguió visible. No se muestreó el PID en cada transición. |
| Cierre en A | PASS | [Aviso Win32](evidence/g3-targeted-stabilization/16-close-confirmation.jpg) y [cancelación](evidence/g3-targeted-stabilization/17-close-canceled.jpg). Al confirmar desaparecieron los tres PID registrados [antes](../../target/g3-targeted-stabilization/mixed-pids-before.json) y [después](../../target/g3-targeted-stabilization/mixed-pids-after.json). |
| Restauración en B | PASS | [Panel sin proceso](evidence/g3-targeted-stabilization/18-restored-no-process.jpg). En la segunda apertura, [Windows registró cero hijos](../../target/g3-targeted-stabilization/restore-check.json) a los cuatro segundos. La revisión se cargó con Load. |
| Divisor y ancho reducido en B | PASS | Observación directa en la segunda apertura. El divisor pasó de y≈654 a 435 y volvió a 655. En la captura de 902 px de ancho el diff paralelo mantuvo ambas columnas, numeración y acciones sin solaparse. Estas vistas adicionales se observaron en la sesión interactiva, sin JPEG adicional en el repositorio. |
| Memory en A | PASS | [Personal](evidence/g3-targeted-stabilization/13-memory-personal.jpg), [Project](evidence/g3-targeted-stabilization/14-memory-project.jpg) y [Module](evidence/g3-targeted-stabilization/15-memory-module.jpg). El campo de ruta solo aparece con Module. |
| Nueva escritura física y conflicto CAS | NOT TESTED | Se conserva la validación histórica y la suite automática. |
| DPI 125 % | PASS | Ventana de la primera ejecución de B a 120 DPI. |
| DPI 100, 150 y 200 % | NOT TESTED | No se cambió la configuración global. |

### Recorte de la StatusBar

En la [primera apertura de B](../../target/g3-targeted-stabilization/hunks-ui.stderr.log), el borde inferior del marco estaba en y=1216 físicos. El cliente de 1440×864 unidades asignó a la barra y=839,2 y altura 24,8. La [captura](evidence/g3-targeted-stabilization/18-restored-no-process.jpg) mide 1442×882 frente a unos 1442×895 del marco completo. En la segunda apertura, a 1442×932 y 902×932, se leyeron completos «0 active sessions», «1 tab» y «ConPTY». Los datos apuntan a recorte del marco visible en la captura original. No se reprodujo una pérdida de altura dentro del layout GPUI.

## Verificación del candidato

La generación del diff unstaged usaba un único intervalo para modificaciones distantes. En B se agrupan los cambios por ventanas de contexto, se calculan por separado los rangos antiguo y nuevo y se prueban los rangos vacíos. Los tres encabezados observados coinciden con `git diff --no-ext-diff --no-textconv -U3 -- src/medium.rs` en las líneas 7, 47 y 87. El encabezado de rama se limita a una línea. Solo cambiaron `review_git.rs` y `native/workspace/review.rs` entre los manifiestos de A y B.

- A · `8B4AB54BE09C9297655A150AEA8C1ADE879F0E885E9DCBF5B259F5FF694803AF` · [identidad](../../target/g3-targeted-stabilization/release-identity.json) · [Defender](../../target/g3-targeted-stabilization/defender-scan.json).
- B · `7C5F3F0D043A4E8FDC7D9531CC4D1B5EDACECC5F204DC4CF0B9C59B7617E526C` · 20.354.048 bytes · [ruta, HEAD y Cargo.lock](../../target/g3-targeted-stabilization/release-hunks-identity.json) · [manifiesto posterior](../../target/g3-targeted-stabilization/source-manifest-hunks.csv) · [diff local](../../target/g3-targeted-stabilization/source-diff-hunks.patch).
- B · **PASS** en [fmt, check, Clippy y test](../../target/g3-targeted-stabilization/checks-hunks.txt), [127 pruebas sin fallos](../../target/g3-targeted-stabilization/tests-hunks.log) y [build release Windows x64](../../target/g3-targeted-stabilization/release-hunks-result.txt), todos con salida 0.
- Antes del ajuste de hunks, [cuatro pruebas optativas](../../target/g3-targeted-stabilization/optatives.txt) pasaron tras corregir el entorno. El primer intento VT salió con 101 al faltar el intérprete configurado. Con RYFTCODE_G0_PYTHON explícito, el [reintento VT](../../target/g3-targeted-stabilization/vt-retry.log) pasó ambas pruebas. [PowerShell 7](../../target/g3-targeted-stabilization/pwsh.log) y [20 sesiones](../../target/g3-targeted-stabilization/conpty20.log) también pasaron. [Audit y deny](../../target/g3-targeted-stabilization/audits.txt) salieron con 0 y se mantienen 11 avisos permitidos con el mismo lockfile.
- B · [Defender sin detecciones](../../target/g3-targeted-stabilization/defender-hunks.log), [hash estable](../../target/g3-targeted-stabilization/defender-hunks.json) y [ejecución autorizada](../../target/g3-targeted-stabilization/hunks-ui.json) con el perfil descartable. SEC-G1-001 permanece **OPEN**. G3 sigue **PENDING** por los casos físicos restantes, la validación independiente y OpenCode en vivo. G4 no se inició.
