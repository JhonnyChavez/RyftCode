# G2-UI-R3 — Pulido visual

**12 de diciembre de 2026 · PENDING.** El propietario autorizó la compilación local de R3. La apertura y las ocho capturas requieren habilitar el candidato conforme a SEC-G1-001. [Criterios del incidente](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).

## Cambios

- Home sitúa la marca, el compositor y el proyecto como un grupo, con centro objetivo al 48 % del canvas. Calcula el desplazamiento con la altura disponible, mantiene el SVG de RYFTCODE y reduce su altura antes de recortar controles. El contenido puede desplazarse verticalmente en ventanas demasiado bajas.
- El compositor mantiene el nombre editable y el lanzamiento real. La fila inferior alinea los controles a 32 px. El botón de lanzamiento conserva el naranja en estado activo y usa una superficie neutra al estar deshabilitado.
- La navegación conserva la preferencia explícita de la sidebar. Se espacian los proyectos y se atenúan las sesiones detenidas sin reducir el contraste del nombre seleccionado ni de los fallos. Se preservan los contadores, filtros y menús.
- La barra interior pasa a 34 px y las pestañas a 30 px. Windows conserva el marco y sus controles del sistema. Las herramientas de terminal se ocultan en Home.

Se revisaron la [última Home histórica disponible](evidence/g2-workspace/01-home.jpg) y las referencias de OpenCode aportadas anteriormente. El informe de R2 registra la aceptación visual bloqueada. No hay una captura R2 de Home archivada para comparar directamente. [Informe R2](G2-UI-R2-REFINEMENT.md).

## Evidencia

| Comprobación | Estado | Resultado |
|---|---|---|
| Formato y metadatos Windows x64 | PASS | Ambos comandos salieron con 0. 4 miembros, 456 nodos y SHA-256 de Cargo.lock conservado. [Registro](evidence/g2-ui-r3/static-checks.txt) |
| Geometría estimada | PASS | 72 combinaciones de tres resoluciones, cuatro escalas, chrome normal o maximizado y sidebar colapsada, a ancho inicial o máximo. Se asumieron 90 y 70 px lógicos de chrome, respectivamente. El grupo cupo y su centro quedó entre 48 % y 50 %. [CSV](evidence/g2-ui-r3/layout-estimates.csv) |
| Repetición de Ctrl+C con el binario de pruebas existente de R2 | INTERMITENTE | 7 de 8 ejecuciones aisladas pasaron. La primera volvió a agotar el tiempo de espera de la salida `BACK`. [Repeticiones](evidence/g2-ui-r3/ctrl-c-r2-repetitions.log) · [Fallo original](../../target/g2-ui-r2-local/evidence/test-initial.log) |
| Check y Clippy estricto de R3 | PASS | Ambos comandos salieron con 0. [Comandos](../../target/g2-ui-r3-local/evidence/exit-codes.txt) |
| Auditorías R3 | PASS | Las dos salieron con 0 en modo offline. Cargo Audit registró los 11 avisos de mantenimiento. [Resultados](../../target/g2-ui-r3-local/evidence/audits-exit.txt) |
| Suite R3 y regresiones optativas | PASS | 66 pruebas principales y cuatro optativas, cero fallos. La suite se ejecutó con un hilo de pruebas después del build. Ctrl+C pasó en esa corrida. [Suite](../../target/g2-ui-r3-local/evidence/test.log) · [Comandos](../../target/g2-ui-r3-local/evidence/exit-codes.txt) |
| Build release Windows x64 | PASS | Código 0 en 6 min 13 s. [Build](../../target/g2-ui-r3-local/evidence/build-release.log) |
| Arranque, restauración, foco, splits, cierre, DPI físico y ocho capturas | BLOCKED | Falta el contraste independiente y la habilitación de apertura conforme a SEC-G1-001. |

El fixture espera 250 ms tras encolar Ctrl+C y luego escribe el comando de comprobación. Ese éxito confirma únicamente que el comando quedó en cola. El fallo también ocurre en aislamiento, así que la concurrencia de la suite por sí sola no explica la intermitencia. La disponibilidad del prompt después de la interrupción es una hipótesis pendiente. La próxima corrida instrumentada debe registrar el envío de ETX, el primer prompt posterior y la escritura del comando de comprobación antes de cambiar el test o el motor.

Capturas previstas tras habilitar el candidato: Home con ambas posiciones de sidebar, proveedores, proyectos, ventana maximizada, ventana pequeña, dos terminales y cuatro terminales paralelas.

## Identidad del ejecutable

- `target/g2-ui-r3-local/release-build/x86_64-pc-windows-msvc/release/ryftcode.exe`. PE AMD64 de 18 428 416 bytes, sin firma Authenticode. SHA-256 `2EE7B5FCFA5251055DA7CBB4EF05F224F500E17A8FBB0C41EF2F2C82B693E3D2`. Se verificaron las 114 entradas del manifiesto después del build y coincidieron sus hashes. [Identidad](../../target/g2-ui-r3-local/evidence/release-identity.json) · [Manifiesto](../../target/g2-ui-r3-local/evidence/source-inputs.csv).
- Defender confirmó protección en tiempo real antes del build y después del examen, con firmas `1.465.64.0`. El examen personalizado devolvió 0 e informó que no encontró amenazas. No se registraron eventos 1116 ni 1117 en el intervalo consultado. El SHA-256 coincidió antes y después. [Examen](../../target/g2-ui-r3-local/evidence/defender-scan.log) · [Eventos](../../target/g2-ui-r3-local/evidence/defender-events.json) · [Estado final](../../target/g2-ui-r3-local/evidence/defender-after.log).

## Inventario y contratos para G3

| Componente reutilizable | Contrato pendiente de definir para G3 |
|---|---|
| Workspace Shell de GPUI | Identidad, restauración y foco de vistas heterogéneas. Cierre de vista separado del ciclo de vida de la sesión. |
| Compositor de sesión de Home | Selección de proyecto y proveedor, borrador y lanzamiento. Un futuro compositor de conversación debe definir su propio contrato de envío y confirmación. |
| Pane Tree y WorkspaceManager | Tipo de vista y referencias persistentes que permitan dividir, mover y restaurar paneles mixtos. |
| Project Manager | Identidad de proyecto y directorio efectivo para cada sesión y solicitud de herramientas. |
| Storage Engine | Versionado, migración, compatibilidad con layouts G2 y política explícita para nuevos campos persistidos. |
| Catálogo local de proveedores | Capacidades negociadas, disponibilidad, protocolo y estado derivado de eventos verificables. |
| SessionManager | Identidad estable, estado de proceso separado del estado de conversación y rutas de cancelación y cierre. |
| Terminal Engine | Sesión PTY, entrada, resize y snapshots de pantalla. El transporte estructurado necesita eventos y estados propios. |

El inventario documenta puntos de integración. G3 requiere autorización por separado. [Contrato de integración de agentes](../agent-integration.md).
