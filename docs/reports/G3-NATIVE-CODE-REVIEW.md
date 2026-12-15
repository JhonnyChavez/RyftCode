# G3 · Native Code Review Workspace

**14 de diciembre de 2026 · PENDING.** Se implementaron vistas de revisión nativas dentro del árbol de panes. La aceptación visual y la integración real de OpenCode siguen pendientes. SEC-G1-001 permanece **OPEN**, G1 y G2 siguen técnicamente **PENDING** y G3-02, G4 y G5 quedan fuera de esta ejecución. [Decisión y dependencias](../adr/0005-g3-conditioned-transition.md) · [Incidente](SEC-G1-001-INCIDENT-REPORT.md).

## Implementación

La integración UI/UX posterior añadió estados de filtro, recarga de contexto completo acotada y apertura explícita del directorio que contiene un archivo mediante Windows Explorer. Conserva los resultados de esta corrida por separado. [Evidencia actual](G3-UI-UX-INTEGRATION.md).

| Área | Entrega | Límites actuales |
|---|---|---|
| G3-05b · Files | Árbol expandible con carga perezosa y filas virtualizadas. Indicadores por extensión, búsqueda acotada por nombre, actualización, selección, copia de ruta y apertura del visor. | 1 000 entradas por listado y hasta 10 000 visitas por búsqueda. Se omiten reparse points. La enumeración usa rutas y puede verse afectada por cambios concurrentes del filesystem. |
| G3-05c · Code | Vista de solo lectura en Azeret Mono. Número de línea, scroll horizontal y vertical, búsqueda literal, navegación, selección de rango por líneas y copia. Resaltado léxico ligero para Rust, JS, TS, JSON, TOML, Markdown y Python. | 1 MiB UTF-8, 50 000 líneas visibles y límite de 4 096 caracteres dibujados por línea. La detección binaria es heurística. Selección por carácter y navegación por varias coincidencias de una misma línea pendientes. |
| G3-07 · Git y Changes | Identidad en la raíz, rama, detached HEAD, índice, nuevos, eliminados del worktree, ediciones de texto sin conversión y conflictos por índice. Grupos, filtro, recuento de rutas distintas y refresh. | Hasta 128 archivos rastreados por pasada y un presupuesto adicional de bytes. Se excluyen rutas con filtros o conversión local activa y repositorios con `.git` enlazado. La comparación directa de bytes bajo la configuración aislada de Git puede diferir del estado que calcula el perfil Git habitual. La cobertura parcial se muestra en pantalla. |
| G3-07a · Diff | Unified y side-by-side, pares de líneas, numeración, contexto plegable y navegación por hunks. Diff staged, renombres staged con ambas rutas, ediciones unstaged de texto sin conversión, archivos nuevos y eliminados, indicador binario y copia. | 2 MiB de stdout por comando Git, 40 000 filas del visor y un millón de celdas de comparación para ediciones unstaged. Los conflictos se enumeran, su diff de tres vías sigue pendiente. |
| G3-05a/e · G3-07b | Las seis clases de pane comparten tabs, splits, resize y maximización existentes. Los comandos Coding y Review abren las vistas disponibles y el comando Split review reutiliza el pane activo. Layout 3 con referencias y carga explícita al restaurar. | Aceptación visual y secuencias con conversación o terminal reales pendientes bajo un candidato habilitado. |

El explorador y Git se ejecutan en hasta cuatro workers de revisión simultáneos por workspace. La lectura de archivos verifica en Windows la ruta final del handle abierto antes de leer. La vista descarta respuestas obsoletas y cancela consultas Git en vuelo al cerrar. Los límites de ruta y el Job Object del producto no se usan como aislamiento del sistema operativo. Git usa argv explícito, repositorios locales, sin clean filters de worktree, diff externo, textconv, submódulos, locks opcionales ni lazy fetch. Los cambios unstaged de texto se comparan con el blob del índice en memoria, con un límite de trabajo. [Contratos](../g3-review-contracts.md) · [Diff de Git](https://git-scm.com/docs/git-diff) · [Opciones de Git](https://git-scm.com/docs/git).

Se evaluó Tree-sitter como opción para parseo preciso y selección futura de tokens. Esta entrega usa resaltado léxico con coste acotado y cero dependencias nuevas. Los archivos principales son `review_files.rs`, `review_git.rs`, `native/workspace/review.rs`, `native/workspace/review/document.rs`, los contratos de persistencia en `ryftcode-storage/src/layout.rs` y los puntos de integración de la vista. También se actualizó `.gitignore`.

Cuando se autorice la apertura del candidato, seleccionar un proyecto y usar **Files** o **Changes** en la barra lateral. En **Ctrl+Shift+P** están **Open file explorer**, **Open Git changes**, **Open coding workspace**, **Open review workspace** y **Split review with active pane**. Un doble clic en Files abre el visor y un clic en un cambio abre el diff. Al restaurar una vista, usar **Load** para volver a consultar el proyecto.

## Preparación del primer commit

Git presenta `main` sin commit inicial y el índice vacío. Para el primer commit revisado, incluir manifiestos y lockfile, toolchain, código de los cuatro crates, vendor y parche de Alacritty con licencia, assets aprobados, fixtures sintéticos, scripts de validación y documentación revisada. Mantener fuera del índice cachés, `target`, binarios, cuarentena, credenciales, perfiles privados, bases de datos, conversaciones y logs con datos del equipo. Los snapshots anteriores permanecen en sus ubicaciones de evidencia. Revisar el conjunto de paths por nombre y contenido antes de prepararlo.

La propuesta usa `main` para bases revisadas, `develop` para integración local y ramas `feature/<tema>` para cambios acotados. El primer commit, la creación de ramas y cualquier publicación siguen pendientes de autorización.

Las comprobaciones de exclusión confirmaron que Git ignora `target`, el SQLite ficticio y `.env`. `.env.example`, la fuente Azeret Mono y el módulo de exploración siguen visibles para revisión. [Comandos y códigos de salida](../../target/g3-native-review/version-control.txt).

## Evidencia de validación

Las comprobaciones se ejecutaron en Windows x64 con Cargo/Rust 1.100.1 y Git 2.54.0.windows.1. Las 91 pruebas principales y cuatro optativas del hito anterior se conservan como evidencia histórica. La corrida nueva se registra por separado.

| Comprobación | Estado | Evidencia |
|---|---|---|
| Formato, check de todos los targets y Clippy estricto | PASS | Salida 0 en los tres comandos. [Formato](../../target/g3-native-review/fmt.txt) · [Check](../../target/g3-native-review/check.txt) · [Clippy](../../target/g3-native-review/clippy.txt) |
| Suite de Rust | PASS | 101 aprobadas, cero fallos, siete optativas omitidas por el comando principal. Incluye árbol de 1 001 entradas, límites y Unicode, lectura binaria rechazada, Git sin HEAD, staged y unstaged, rename NUL, hunk, cancelación y timeout, y layout mixto compatible. [Suite](../../target/g3-native-review/tests.txt) |
| Optativas de regresión | PASS | Dos pruebas de interacción VT, PowerShell 7 y 20 ConPTY. [VT](../../target/g3-native-review/vt-native.txt) · [PowerShell 7](../../target/g3-native-review/pwsh7.txt) · [20 ConPTY](../../target/g3-native-review/conpty20.txt) |
| Auditorías offline | PASS | Salida 0 para audit y deny. Audit conserva los 11 avisos de mantenimiento. [Audit](../../target/g3-native-review/audit.txt) · [Deny](../../target/g3-native-review/deny.txt) |
| Filtros de Git | PASS | El repositorio ficticio contiene un filtro requerido sin ejecutable. Los comandos de revisión devolvieron su índice, excluyeron la ruta con conversión del análisis de worktree y conservaron el diff de texto ordinario. [Suite](../../target/g3-native-review/tests.txt) |
| Contrato CLI para conflictos | PASS | Un índice sintético con etapas 1, 2 y 3 devolvió el archivo esperado, delimitado por NUL. [Prueba Git](../../target/g3-native-review/git-conflict-cli.txt) |
| Junction y enlace simbólico Windows | BLOCKED | La creación de la junction devolvió acceso denegado. El enlace simbólico pidió privilegios de administrador. [Fixture](../../target/g3-native-review/windows-link-fixture.txt) |
| ACL denegada y UNC real | NOT TESTED | Falta ejecutar esos fixtures contra el servicio de archivos. Las regresiones locales cubren traversal, rutas absolutas y ADS. |
| Conflicto y renombrado de punta a punta | NOT TESTED | Se ejercitaron la salida CLI del conflicto, el parseo NUL de rename y los hunks sintéticos. La integración con GPUI queda pendiente. |
| Capturas, foco, resize, scroll, selección y reapertura en ventana | BLOCKED | Requieren ejecución del candidato autorizado por SEC-G1-001. |

El primer fixture Git falló con salida 128. Una prueba dirigida confirmó que Git para Windows rechazaba rutas verbatim en su entorno de configuración. El servicio fija `.git`, el índice y el worktree con rutas relativas al directorio ya validado del hijo. El fixture pasó tras el cambio. [Corrida inicial](../../target/g3-native-review/checks-targeted.txt).

## Release local y decisión

El release Windows x64 final compiló con salida 0 en 15,94 s con caché de compilación. La primera compilación de esta iteración, en destino nuevo, tardó 275,27 s. Se verificaron las 127 entradas de fuentes del candidato final antes y después del build. El ejecutable mide 19 800 064 bytes, carece de firma Authenticode y su SHA-256 es `4D1B77174E69C8FCDD0A6E2077DF9BACB01B94FD64075650420F7DDF3433F34E`. El candidato anterior conserva `B71F729476FFE28591159CF27107861E8B49C1DE34AACD255A8CA6621D8F5C5D` y el lockfile conserva su hash. [Build final](../../target/g3-native-review/build-release.txt) · [Primer build](../../target/g3-native-review/first-build/build-release.txt) · [Identidad](../../target/g3-native-review/release-identity.json) · [Manifiesto](../../target/g3-native-review/SOURCE-MANIFEST.csv).

Defender informó antivirus y protección en tiempo real activos. El examen estándar del archivo devolvió 0 e informó que no encontró amenazas. El SHA-256 posterior coincidió. El ejecutable quedó sin abrir. [Estado anterior](../../target/g3-native-review/defender-before.json) · [Examen](../../target/g3-native-review/defender-scan.txt) · [Estado posterior](../../target/g3-native-review/defender-after.json) · [Verificación posterior](../../target/g3-native-review/post-build.json).

**PENDING.** Continúan pendientes el contraste independiente de SEC-G1-001, aceptación visual de las vistas, matriz Windows de enlaces y ACL, y los hitos reales de OpenCode y Codex. La revisión de worktree y la selección fina siguen con los límites registrados arriba.
