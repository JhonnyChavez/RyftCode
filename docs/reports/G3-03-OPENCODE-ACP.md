# G3-03 · Primera integración vertical de OpenCode ACP

**12 de diciembre de 2026 · implementación inicial, integración real pendiente.** El instalador local anuncia versión 1.3.13 en los metadatos del ejecutable. Se registró su SHA-256 sin invocarlo. Las capacidades reales requieren un handshake autorizado. [Inventario](evidence/g3-agent-foundation/opencode-inventory.json) · [Código de OpenCode v1.3.13](https://github.com/anomalyco/opencode/tree/v1.3.13) · [Documentación ACP de OpenCode](https://opencode.ai/docs/cli/acp/).

El adaptador usa JSON-RPC 2.0 con mensajes UTF-8 delimitados por saltos de línea. Valida la versión 1 al inicializar, correlaciona IDs y limita frames, ráfagas de lectura, colas y plazos. Crea sesión para un directorio absoluto, envía texto, aplica fragmentos y permite cancelar. El transporte Windows usa un Job Object asignado al crear el proceso y una lista explícita de los tres handles stdio heredados. Descarta stderr y deja la lectura y escritura al worker. [Transporte ACP](https://agentclientprotocol.com/protocol/v1/transports) · [Inicialización ACP](https://agentclientprotocol.com/protocol/v1/initialization) · [Atributos de proceso Win32](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-updateprocthreadattribute).

GPUI incorpora la acción OpenCode conversation en el menú de Home. La apertura pide confirmación con ejecutable y proyecto. La vista tiene lista nativa virtualizada, copia de texto, compositor de texto multilínea, cancelación, estado de herramienta y desconexión. La vista actual permite rechazar solicitudes de permiso. La aprobación gráfica queda pendiente de presentar y verificar el alcance de la herramienta. El adaptador admite correlación de una decisión única y cierra la conexión si expira un permiso. El proceso recibe un entorno acotado y opciones de permiso restrictivas. Es preciso verificar las reglas efectivas del proveedor antes de aceptar la integración, especialmente con configuración local de usuario. [Implementación de configuración de permisos en OpenCode v1.3.13](https://github.com/anomalyco/opencode/blob/v1.3.13/packages/opencode/src/config/config.ts).

## Continuación del 13 de diciembre de 2026

La vista incorpora un compositor inferior multilínea, Markdown nativo acotado, tablas simples, código con copia y desplazamiento horizontal, y enlaces pasivos. Los selectores Home separan la conexión ACP de la CLI. El encabezado presenta nombre de modelo o modo cuando el ID actual coincide con el catálogo recibido en `session/new`. Cambiar estas opciones, seleccionar texto directamente en los bloques de código y reanudar una sesión externa siguen pendientes. La recuperación local muestra la conversación desconectada y conserva título, proveedor, proyecto y fecha, además del layout. [OpenCode v1.3.13, creación de sesión](https://github.com/anomalyco/opencode/blob/v1.3.13/packages/opencode/src/acp/agent.ts#L1165-L1176).

El drenaje independiente de stderr retiene un búfer de 16 KiB durante cada lectura. Con `RYFTCODE_ACP_DIAGNOSTICS=1` el transporte expone conteos y estado de drenaje. El worker emite solamente ese resumen en la salida diagnóstica local. La regresión Windows verificó el drenaje simultáneo con 2 MiB de stderr y JSON fragmentado en stdout de un proceso de prueba. [Registros de pruebas](evidence/g3-opencode-live/tests.txt).

### Permisos P0

La UI revisada muestra el título, tipo y ubicaciones declaradas, y advierte que el alcance sigue sin verificar. Ofrece rechazo de una vez cuando el proveedor lo admite y cancelación ACP. El adaptador rechaza cualquier intento de aprobación y cierra la conexión ante timeout o repetición de ID. [Matriz efectiva y evidencia](G3-OPENCODE-LIVE-INTEGRATION.md#permisos-p0).

El código de 1.3.13 mezcla `OPENCODE_PERMISSION` con reglas existentes. El comodín denegado y el directorio seleccionado, por sí solos, carecen de evidencia como barrera para todas las reglas efectivas y configuraciones locales. La habilitación del caso real debe comprobar la precedencia en un proyecto temporal y confirmar que los permisos funcionan con la configuración concreta. ACP y Job Objects proporcionan transporte y supervisión de procesos, respectivamente. [Combinación de reglas de OpenCode v1.3.13](https://github.com/anomalyco/opencode/blob/v1.3.13/packages/opencode/src/config/config.ts#L1340-L1368).

## Validación y límites

- Formato, check para todos los targets, Clippy estricto y auditorías offline devolvieron 0. Se conservan los 11 avisos de mantenimiento. [Comandos](../../target/g3-opencode-local/evidence/exit-codes.txt) · [Auditorías](../../target/g3-opencode-local/evidence/audits-exit.txt).
- Pasaron 83 pruebas del workspace y cuatro optativas. Se ejecutaron fixtures de framing y negociación ACP, streaming y cancelación en memoria, permisos, metadatos de stderr y persistencia de layouts. Ctrl+C pasó en la suite. [Suite](../../target/g3-opencode-local/evidence/fixtures.log).
- El handshake de `opencode acp`, el streaming real, el comportamiento de permisos de la versión instalada, la convivencia con PowerShell y Codex CLI, la limpieza efectiva de procesos y handles y las capturas están pendientes.

## Release y examen local del 13 de diciembre de 2026

El release Windows x64 compiló en 2 min 47 s. El PE mide 19 143 680 bytes y carece de firma Authenticode. Se verificaron 122 entradas del manifiesto sin cambios. El SHA-256 del release es `8F6530F9CF371E7E5B07EA4B4862F51CBB71A62255BB77EC25F93F1CE68148E5`. [Build](../../target/g3-opencode-local/evidence/build-release.log) · [Identidad](../../target/g3-opencode-local/evidence/release-identity.json) · [Manifiesto](../../target/g3-opencode-local/evidence/source-inputs.csv).

Defender confirmó protección en tiempo real antes y después, con firmas `1.465.64.0`. El examen informó que no encontró amenazas. El SHA-256 coincidió antes y después y la consulta devolvió cero eventos 1116 y 1117 en el intervalo. [Examen](../../target/g3-opencode-local/evidence/defender-scan.log) · [Eventos](../../target/g3-opencode-local/evidence/defender-events.json).

SEC-G1-001 continúa OPEN. El gate G3-08 y la aceptación técnica de G1 y G2 conservan sus estados. El endurecimiento posterior sólo está validado mediante compilación y pruebas de desarrollo. El release existente conserva su SHA-256 y continúa pendiente de contraste independiente. [Seguimiento de integración real](G3-OPENCODE-LIVE-INTEGRATION.md) · [Transición](../adr/0005-g3-conditioned-transition.md) · [Incidente](SEC-G1-001-INCIDENT-REPORT.md).
