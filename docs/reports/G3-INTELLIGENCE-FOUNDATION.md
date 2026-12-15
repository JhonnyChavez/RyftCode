# G3 — Intelligence Foundation

**15 de diciembre de 2026 · G3 PENDING · SEC-G1-001 OPEN.** Fundación local y explícita dentro de G3. La aceptación física de R5 y la validación en vivo de OpenCode conservan prioridad. Codex App Server permanece después de ese hito conforme a ADR 0005.

## Alcance y procedencia

Se integró el paquete aportado por el propietario mediante diferencias sobre el roadmap vigente. Se conservaron los IDs oficiales, las subtareas locales G3-05a–e y G3-07a/b, el backlog UI y los resultados históricos. La ampliación de G4, los criterios adicionales propuestos para G5 y G6 quedan como propuestas. [Especificación Intelligence](../RYFTCODE-INTELLIGENCE-MASTER-SPEC.md) · [Propuesta consolidada](../ROADMAP-INTELLIGENCE-CONSOLIDADO.md) · [Roadmap vigente](../roadmap.md) · [ADR 0007](../adr/0007-independent-intelligence.md).

El workspace sigue compuesto por `ryftcode-core`, `ryftcode-storage`, `ryftcode-app` y `ryftcode-terminal`. Los contratos de agente externo siguen en Core y el transporte ACP existente en App. No hay incorporación de dependencias, recursos, prompts ni servicios de Command Code. Las fuentes de esta entrega son los requisitos del paquete y las implementaciones originales del repositorio. Las referencias históricas a investigación pública del paquete mantienen su propia procedencia. Se preservaron el lockfile, la UI/UX Master Spec, el motor PTY y el candidato R5. El repositorio carece de HEAD, por lo que la revisión local se identifica con un inventario de fuentes.

| Baseline histórica | Evidencia preservada |
|---|---|
| G3-UI-R4 | 107 pruebas principales y cuatro optativas. SHA-256 `4930A22A5B72B892F415EAC6C2EBB5F9DD421C823E473753421C6CB3AB4F2E8E`. [Informe](G3-UI-R4-VISUAL-FIDELITY.md). |
| G3-UI-R5 | 112 pruebas principales y cuatro optativas. SHA-256 `663DCAFB36526C4B52ECE128E81FBAD3AC599708AF146ED7777A63942B63E89E`. Física PENDING. [Informe](G3-UI-R5-NATIVE-SHELL.md). |
| OpenCode y gates anteriores | Se conservan los escenarios de política efectiva pendientes, las restricciones de aprobación y el contraste independiente. [Informe en vivo](G3-OPENCODE-LIVE-INTEGRATION.md) · [SEC-G1-001](SEC-G1-001-INCIDENT-REPORT.md). |

## Implementación por ID

| ID | Implementación | Validación de esta entrega |
|---|---|---|
| G3-I01 | Contratos pasivos de scope, revisión, identidad de herramienta, efecto, solicitud de revisión, errores, evidencia y presupuesto. | PASS · los fixtures prueban denegación predeterminada, alcance, expiración, revisión de política, argumentos distintos y reserva atómica. |
| G3-I02 | Memoria manual en el worker SQLite. Ámbitos exactos, búsqueda textual, revisión, CAS, activación y borrado. | PASS · pruebas locales de migración v2, aislamiento entre proyectos y módulos, reapertura, Unicode, duplicados, conflicto y borrado. |
| G3-I03 | Plan con revisión exacta, manifiesto de Context y verifier determinista para Evals sintéticos. | PASS · pruebas de revisión/digest, presupuesto, proyecto y evidencia requerida. |
| G3-I04 | Settings → Memory y Command Palette → Memory settings. Acciones reales con confirmación SQLite asíncrona, búsqueda, preview, errores de conflicto y diálogo de borrado. | BLOCKED para aceptación física. Check y Clippy incluyen la aplicación. Quedan por ejecutar el recorrido GPUI, IME, foco y persistencia observada desde la ventana. |

### Contratos de ejecución y evaluación

`ryftcode-core/src/intelligence/mod.rs` reutiliza `ProjectId`, `AgentSessionId` y `ToolCallId`. `RunScope` usa revisión y tiempo monotónico. La política solo deniega o construye una solicitud de confirmación. La solicitud liga operación, argumentos normalizados, identidad de recursos, versión, alcance y expiración. `ExecutionGrant` es un tipo opaco sin emisor en esta fase. Los fingerprints son identidades suministradas por el futuro normalizador. Los contratos actuales no autentican esas entradas ni abren recursos.

`planning.rs` limita textos y número de entradas, comprueba identificación de revisión, rechaza contexto de otro proyecto, impide promover datos de memoria o archivos a instrucciones de confianza y valida el presupuesto agregado. Evals conserva fallos y usa `NOT TESTED` cuando falta evidencia para acreditar un PASS. Solo trabaja con observaciones sintéticas suministradas por el fixture. Plan y Context carecen de scheduler, resolver de archivos y vía de envío.

### Memoria, migración y borrado

`003_explicit_memory.sql` registra la versión 3 en la transacción existente. Añade `memory_records`, `memory_revisions` e índices por ámbito y clave activa normalizada. Cada mutación usa el worker existente. Las mutaciones con una revisión antigua fallan sin sobreescribir el registro. Proyecto y módulo usan UUID persistente. Una clave de módulo representa un identificador relativo y no accede a la ruta. La búsqueda textual Unicode usa el conjunto acotado de entradas del ámbito. No se agregaron FTS ni embeddings.

Se admiten hasta 1000 registros y hasta 100 revisiones por registro. El límite de texto del repositorio es de 4096 bytes. El origen es manual y la UI muestra una revisión, estado y preview local. Eliminar una memoria retira el registro y sus revisiones de la base activa. La confirmación para quitar un proyecto ahora advierte sobre el borrado de sus memorias de proyecto y módulo. No afecta las memorias personales ni las de otros proyectos. La migración no modifica sesiones ni layouts existentes. Una base migrada a v3 debe permanecer con un binario compatible. Ante una reversión, usar una copia previa autorizada en una raíz separada.

El rechazo de secretos usa marcadores conocidos. No garantiza detección completa. Los errores de interfaz y la representación `Debug` del repositorio evitan exponer el texto. SQLite WAL o copias de seguridad pueden conservar datos previos. No hay captura de prompts, transcripción, inferencia automática ni inclusión de memoria en contexto del proveedor.

## Pruebas y artefactos

Windows x64 y toolchain Rust/Cargo 1.100.1 fijado. Los comandos registrados se ejecutaron offline con el lockfile existente. Se hicieron pruebas nativas de procesos de fixture, sin abrir un candidato de la app ni un proveedor autenticado. La tarea es una fundación interna. No se generó un release nuevo. [Comandos y códigos de salida](../../target/g3-intelligence-foundation/checks-final.txt) · [Toolchain](../../target/g3-intelligence-foundation/toolchain.txt).

| Comprobación | Resultado | Evidencia |
|---|---|---|
| `fmt`, check all-targets y Clippy estricto | PASS · 0 | [Formato](../../target/g3-intelligence-foundation/fmt-final.log) · [Check](../../target/g3-intelligence-foundation/check-final.log) · [Clippy](../../target/g3-intelligence-foundation/clippy-final.log) |
| Suite serial del workspace | PASS · 122 pruebas principales | [Salida](../../target/g3-intelligence-foundation/tests-final.log) |
| ConPTY optativo | PASS · cuatro pruebas, incluidas dos VT, PowerShell 7 y 20 sesiones. El fixture de 20 sesiones registró disponibilidad a 0.90 s, eco a 0.94 s y salida a 1.07 s. | [VT](../../target/g3-intelligence-foundation/vt-final.log) · [PowerShell](../../target/g3-intelligence-foundation/pwsh-final.log) · [20 sesiones](../../target/g3-intelligence-foundation/conpty20-final.log) |
| Auditorías locales | PASS · 11 avisos históricos de mantenimiento | [Audit](../../target/g3-intelligence-foundation/audit-final.log) · [Deny](../../target/g3-intelligence-foundation/deny-final.log) |
| Release de Intelligence | NOT TESTED · esta entrega usa pruebas de desarrollo | Se preservó el candidato R5 |
| Recorrido GPUI, capturas, R5 físico y proveedor real | BLOCKED · contraste y autorización de ejecución pendientes | [SEC-G1-001](SEC-G1-001-INCIDENT-REPORT.md) |

El SHA-256 del lockfile sigue en `EEDD7303771F3691AAADE63CAF113077CD3B6E750370A4C629722C65BEA85E06`. El inventario contiene 138 entradas, SHA-256 `B3E6B9AED585813AC4E9709EB6D677C95A42E2D86B25010FD2ACACDF4810BE15`. La consulta al cierre confirmó Defender en modo normal y protección en tiempo real activa. [Inventario local de fuentes](../../target/g3-intelligence-foundation/SOURCE-MANIFEST.csv) · [Estado de Defender](../../target/g3-intelligence-foundation/defender-status.json).

## Pendientes

Tras habilitar un candidato específico bajo SEC-G1-001, probar Settings → Memory con una base descartable, dos proyectos y un módulo por proyecto. Verificar foco, IME, guardado/reapertura, colisión, recuperación, confirmación de borrado y ausencia de filtración hacia prompts. La siguiente decisión del propietario concierne al entorno independiente y al hash de la corrida de R5/OpenCode. El runtime de agente propio y las fases futuras mantienen su autorización pendiente.
