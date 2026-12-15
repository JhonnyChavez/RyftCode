# G2 · Native Agent Workspace

Este informe conserva el corte de evolución anterior al cierre de implementación. El sondeo de versiones, soporte restringido de .cmd, configuración de terminal y avisos de escritorio se añadieron después. [Estado actualizado](G2-FINAL-REPORT.md).

**PENDING · 11 de diciembre de 2026.** Se implementó la evolución del workspace dentro del alcance estático autorizado. Compilación, ejecución y seguridad permanecen abiertas.

| Área | Cambios revisados en código | Estado de validación |
|---|---|---|
| G2-01 | Se mantiene la integración de inicio y cierre. | 28 PASS históricos. Integración y pruebas posteriores NOT TESTED. |
| G2-02 | Home GPUI, selector de carpeta, deduplicación, búsqueda, selección, renombre, archivo, restauración y retiro de registros. | NOT TESTED |
| G2-03 | Guarda al cerrar y recupera pestañas, splits, selección, maximización y sesiones detenidas, sin reejecución automática. | NOT TESTED |
| G2-04/05 | Descubrimiento de ejecutables fuera del hilo gráfico con comprobación acotada de cabeceras PE. Apertura explícita en PTY existente con confirmación para agentes detectados. | NOT TESTED. Sondeo de versión y launchers .cmd pendientes. |
| G2-06 | Activity Bar y sidebar con agrupación, búsqueda y filtro de estado real de proceso. | NOT TESTED |
| G2-07 | Archivo de proyectos y sesiones. Busca y elimina registros de sesión, y restaura una vista detenida sin retirar el registro original del archivo. | NOT TESTED |
| G2-08 | Command Palette, ancho y visibilidad de sidebar y perfiles de lanzamiento con proveedor conocido. | NOT TESTED. Edición avanzada de perfiles y preferencias de terminal pendientes. |
| G2-09/10 | Errores de almacenamiento, avisos locales basados en cambios reales de proceso y matriz actualizada. | BLOCKED para release y validación física. Notificaciones de escritorio pendientes. |

Se añadieron una prueba de alias Unicode y archivo de proyecto, una del árbol restaurado con dos ejes y proporciones y comprobaciones de descubrimiento. Se reservan para la siguiente corrida autorizada.

Los módulos de workspace de la app componen GPUI, SessionManager y los repositorios de ryftcode-storage. Se conservan migraciones, dependencias y el parche de Alacritty. [Diseño](../workspace-design.md) · [Integración de agentes](../agent-integration.md).

La lectura de metadatos identificó OpenCode con versión de archivo **1.3.13**, PowerShell 7 **7.7.0.500** y un ejecutable de Codex sin versión PE. Quedan por verificar las versiones efectivas de CLI en ejecución autorizada. Esta revisión carece de capturas, candidato y SHA-256 de ejecutable.

| Verificación estática en Windows | Resultado |
|---|---|
| `cargo fmt --all -- --check` | PASS · salida 0 |
| `cargo metadata --no-deps --format-version 1 --locked --offline` | PASS · salida 0, cuatro crates del workspace |
| SHA-256 de Cargo.lock | PASS · coincide con la revisión previa |
| XML de recursos nuevos y destinos de enlaces locales | PASS · cuatro SVG y cero destinos ausentes en seis documentos |
| Check, Clippy, tests, auditorías, release y smoke de esta revisión | NOT TESTED · entorno de ejecución pendiente de autorización |

[Salida de verificaciones](../../target/g2-workspace-static-evidence/static-checks.txt).

La validación pendiente comienza con la construcción trazable de G2-01/G2 en Windows x64 autorizado, controles de Cargo y smoke GPUI. El recorrido incluye dos proyectos de prueba, cambio a Home preservando procesos, cierre normal y recuperación de la distribución sin lanzar agentes. [Incidente](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo) · [Aceptación](G2-MANUAL-ACCEPTANCE.md).
