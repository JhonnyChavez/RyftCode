# RyftCode — Roadmap ejecutable v1.1 · propuesta de integración Intelligence

La [integración por diferencias](roadmap.md) y [ADR 0007](adr/0007-independent-intelligence.md) son los documentos vigentes. Esta copia conserva la propuesta del paquete y su estado anterior al contraste con el repositorio.

Copia consolidada a partir del roadmap compartido del 12/12/2026, consolidación del 14/12, informes G3 UI y R4, y decisión del propietario del 15/12/2026 de diseñar inteligencia propia. No es el archivo local vigente. Reconciliar también ADR 0006 y los sub-IDs G3-05b/05c/07a ya registrados; no deducir sus nombres exactos. Integrar por diff con la versión local más reciente; no sobrescribir cambios posteriores. Cada fila es una tarea verificable con dependencias por ID. Los gates previos deben aprobarse y el propietario debe autorizar la siguiente fase. P0 es obligatorio para el gate. P1 se puede diferir con aprobación documentada. Consultar `progress.md` para el estado y los resultados medidos.

## G0 — Spike bloqueante (v0.1 candidato)

Cierre administrativo **GO CONDICIONADO para iniciar G1** por autorización del propietario. Gate técnico original **PENDING** con evidencia conservada. G0-01 a G0-06 y G0-08 pasaron. G0-07 requiere evidencia de IME, interacción física con una TUI y DPI por escala. G0-09 tiene mediciones de proceso y GPU por PID con hasta 20 ConPTY. FPS y latencia tecla→presentación requieren una sesión que pueda iniciar la traza ETW. El resultado original de G0-10 sigue BLOCKED. [Deuda transferida](technical-debt.md). [Informe final de G0](reports/G0-FINAL-REPORT.md).

| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G0-01 | — | Inventario de entorno y repo | OS, versiones, cambios del usuario, SDK, GPU, shells y permisos registrados |
| G0-02 | G0-01 | Compatibilidad y licencias | Matriz GPUI/Kit/Alacritty/TTY, revisión/licencia, toolchain exacto, un solo GPUI compatible, ADR preliminar |
| G0-03 | G0-02 | Workspace mínimo | Build reproducible con lockfile y toolchain; sin crates vacíos |
| G0-04 | G0-03 | Ventana y fuentes GPUI | Ventana nativa real, tema, Azeret/Inter y DPI; fallback documentado |
| G0-05 | G0-03 | Emulación y transporte | Fixture local, PowerShell real por ConPTY, ANSI/truecolor, resize grid+PTY, UTF-8 fragmentado |
| G0-06 | G0-04,05 | Renderer y dos panes | Dos sesiones simultáneas, foco independiente, entrada real, cursor, selección, scroll, alternate screen |
| G0-07 | G0-06 | Unicode y TUI | DPI 100/125/150/200%, CJK/emoji/combinantes, IME, mouse/bracketed paste según soporte; fixture determinista; CLI externo opt-in |
| G0-08 | G0-05,06 | Supervisión y estrés | Spawn inválido, Ctrl+C, stop/kill, cierre, output intenso, colas limitadas, sin pérdida de bytes ni fugas observadas |
| G0-09 | G0-07,08 | QA, rendimiento y revisión | Tests, RAM, CPU, GPU por PID, arranque, carga de 2/4/8/20 sesiones, FPS y p50/p95 con presentación ETW, dependencias, licencias y hallazgos con evidencia |
| G0-10 | G0-09 | Gate ADR y reporte | GO solo con núcleo real validado en Windows; limitaciones explícitas, comandos y reproducibilidad; NO-GO/PENDING si no se valida |

## G1 — Foundation v0.1

Inicio autorizado por el GO CONDICIONADO. Gate G1 **PENDING**. G1-07 tiene evidencia automatizada y visual adicional al 125 %. G1-D03 pasó con la evidencia del propietario. G1-D04 pasó en la repetición física de G1-MA-09. El uso del binario de diagnóstico sigue bloqueado por cuarentena. Permanecen pendientes los casos físicos de G1-D01, G1-D02 y G1-D11. La excepción de optimización para G1-D05 a G1-D07 requiere aprobación expresa. [Matriz de la corrida](reports/G1-MANUAL-ACCEPTANCE.md#matriz-de-la-corrida) · [Informe de Foundation](reports/G1-FINAL-REPORT.md) · [Diagnóstico G1-MA-09](reports/G1-MA-09-BUGFIX.md).

| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G1-01 | G0-10 | Tipos core y contratos | IDs de proyecto/sesión/pane/tab, estados de proceso y task separados; unit tests |
| G1-02 | G1-01 | Runtime y supervisor robustos | Handles, eventos ordenados por sesión, cancelación, errores recuperables; UI nunca bloqueada |
| G1-03 | G1-01 | Theme y chrome nativo | Tokens centralizados, logo provisional, tipografía, ventana y foco con contraste |
| G1-04 | G1-02,03 | TerminalView real | Input, scrollback limitado, copy/paste, Unicode, selección, search/jump; fixture TUI |
| G1-05 | G1-02,03 | PaneTree, tabs y splits | Layout arbitrario acotado, resize, foco, mover sin reiniciar proceso, un escritor por sesión |
| G1-06 | G1-04,05 | Ciclo de vida y shortcuts | Close pane no mata implícitamente; cierre app confirmado; teclas respetan TUI; OSC52 bloqueado |
| G1-07 | G1-06 | QA Foundation | Smoke nativo, tests de regresión, build release, README y evidencia; gate del propietario |

## G2 — Native Agent Workspace v0.2

G2 inició con **GO CONDICIONADO administrativo de G1** el 10 de diciembre de 2026. G1 conserva su gate técnico **PENDING**. G2 **PENDING**. G2-01 conserva 28 pruebas aprobadas. El 11 de diciembre se autorizó la evolución estática del workspace, con aceptación pendiente de G2-01. SEC-G1-001 sigue **OPEN** y aplica a todos los candidatos. [ADR vigente](adr/0004-native-agent-workspace.md) · [Estado por tarea](reports/G2-FINAL-REPORT.md).

| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G2-01 | G1-07 | SQLite y TOML | Migraciones transaccionales, config validada, paths OS, instancia única, sin secretos |
| G2-02 | G2-01 | Proyectos y Home nativa | Registro de carpetas locales, canonicalización, selección, búsqueda, archivo, errores accesibles y terminales paralelas |
| G2-03 | G2-01 | Restaurar layout | Layout validado y versionado, sesiones interrumpidas tras reinicio, no reejecución automática |
| G2-04 | G2-02 | Detección de shells/agentes | PATH/override, versión con timeout, PowerShell/CMD/WSL si presentes, launchers Windows seguros |
| G2-05 | G2-04 | New session | Ejecutar CLI original por PTY real; proveedor no instalado se informa; no autenticar por usuario |
| G2-06 | G2-03,05 | Activity Bar, sidebar y búsqueda | Navegación entre Home, Projects y Terminal sessions, agrupación, filtros y estados reales |
| G2-07 | G2-03,05 | Archive | Guardar metadatos, búsqueda, reanudar solo cuando soporte; borrar historial no borra proyecto |
| G2-08 | G2-01,06 | Settings y Command Palette | Tema/fuentes/shortcuts/perfiles persistentes, navegación teclado, opciones unsupported visibles |
| G2-09 | G2-06,07,08 | UX y seguridad | Empty/error states, DPI, contraste, logs rotados, transcripts off, no autoaprobación |
| G2-10 | G2-09 | Gate MVP | E2E de dos proyectos, varios agentes/PTY, restore y cierre; build y pruebas; autorización siguiente |

La corrida local del release autorizado completó la galería de 13 escenarios y verificó cierre, recuperación, archivo, perfil y preferencias. G2-10 sigue **PENDING** por las regresiones físicas pendientes y el contraste independiente de SEC-G1-001. [Resultados por tarea](reports/G2-FINAL-REPORT.md).

## G3 — Agent Conversations & Review v0.3

**Actualización propuesta para integrar al repositorio · 14 de diciembre de 2026.** G3 cuenta con GO CONDICIONADO administrativo según [ADR 0005](adr/0005-g3-conditioned-transition.md). No es GO técnico. G1/G2 PENDING, G2-UI-R3 pendiente de aceptación visual, SEC-G1-001 OPEN. La especificación [UI/UX Master Spec](RYFTCODE-UI-UX-MASTER-SPEC.md) consolida 20 referencias visuales. Esta revisión incorpora la solicitud del propietario de consolidar y avanzar: se permite desarrollar UI y revisión de código independientes en paralelo, sin anticipar Codex App Server ni levantar gates. Registrar esta decisión en un ADR complementario con numeración libre y actualizar progress.md; conservar ADR 0005.

### IDs oficiales y dependencias

| ID | Depende (desarrollo) | Tarea | Criterio de aceptación |
|---|---|---|---|
| G3-01 | G2-10 condicionado por ADR 0005 | AgentAdapter y capabilities | Operaciones Unsupported explícitas, modelos/status/cancelación según capacidades; contratos independientes de proveedor |
| G3-03 | G3-01 | ACP | SDK/compatibilidad real por proveedor, negociación, adapters requeridos y sin acceso global; hito real OpenCode con autorización |
| G3-04 | G3-01; G3-03 para aceptación real | Eventos, runs y aprobaciones | IDs correlacionados, decisiones únicas, timeout no autoriza, métricas N/A si no existen; no depende de G3-02 para desarrollo |
| G3-05 | G3-04; UI independiente puede avanzar con contratos existentes | Timeline estructurada y Mixed Workspace | Composer separado de PTY, no doble ejecución, tool calls/diffs/eventos reales; paneles y documentos independientes; layouts compatibles |
| G3-02 | G3-01 + primer hito vertical real G3-03/04/05 | Codex App Server | Proceso stdio dedicado, framing/IDs/timeouts/límites; mock JSON-RPC bidireccional; esquema fijado; integración real opt-in |
| G3-07 | G2-10 condicionado por ADR 0005; contratos de panel mixto para UI | Git Worktrees, File Explorer, Code Viewer y diff | Args explícitos, repo temporal en tests, opt-in, preservar dirty worktree, sin push/merge automático; revisión solo lectura inicial |
| G3-06 | G3-04 | Notificaciones | Eventos reales, sin datos sensibles por defecto, preferencias locales |
| G3-08 | G2-10 + G3-01,02,03,04,05,06,07 + gates heredados | Gate Intelligence | Tests de protocolos y seguridad, integración opt-in real de OpenCode y Codex, capacidades verificadas, aceptación visual/física y regresiones |

La secuencia ADR se mantiene para integraciones reales: OpenCode antes de Codex. Se habilita una vía de desarrollo de G3-05/G3-07 (Hub, navegación, explorer, Git lectura, diff, layouts) que no depende del proveedor vivo; no elimina criterios del gate. G3-05b figura en el informe de preparación como contrato de revisión/layout; verificar el nombre exacto en `g3-review-contracts.md` y conservar cualquier sub-ID ya creado. Los siguientes IDs G3-UI son auxiliares y no sustituyen los oficiales.

### Backlog UI/UX integrado

| ID auxiliar | Padre | Prioridad | Dependencia | Entrega y aceptación |
|---|---|---|---|---|
| G3-UI-01 | G3-05 | P0 | Storage/proyectos G2 | Hub separado de Nueva sesión, recientes, búsqueda, reapertura sin spawn |
| G3-UI-02 | G3-05 | P0 | Workspace shell | Chrome/tabs compactos; titlebar unificado solo si seguro; fallback nativo aceptable |
| G3-UI-03 | G3-05 | P0 | Command registry G2 | Menús File/Edit/View/Go/Window/Help, acciones reales y foco PTY intacto |
| G3-UI-04 | G3-05 | P0 | G3-01/04 para envío real | Composer dual, RYFTCODE tenue, proyecto debajo, ningún prompt automático |
| G3-UI-05 | G3-01/05 | P0 | Agent registry | Selector runtime/CLI, detección y autenticación separadas |
| G3-UI-06 | G3-01/03/02/05 | P0 según capacidad | Catálogo negociado | Búsqueda, selección confirmada; N/A si no soportado |
| G3-UI-07 | G3-05 | P1 | UI-06 | Gestor de visibilidad local, no inventar modelos |
| G3-UI-08 | G3-03/02/05 | P0 auth necesaria; P1 extras | Métodos oficiales | Conexión real y segura; no copiar credenciales; otros proveedores no bloquean gate |
| G3-UI-09 | G3-05 | P0 settings existentes; P1 i18n/extra | G2-08 | Settings Center, palette, preferencias y validación |
| G3-UI-10 | G3-05/07 | P0 | Pane tree + review services | Coding/Review/Parallel/Terminal, chat, tabs internas, archivos y diff; no pérdida de sesiones |
| G3-UI-11 | G3-04/05 | P0 métricas N/A; P1 export/desglose | Eventos/capacidades | Context Inspector, tokens acumulados vs ocupación, privacidad |
| G3-UI-12 | G3-07 | P1 | Project identity + detector | Open in de editores detectados y Copy path, args seguros |

P1 solo puede diferirse con aprobación documentada. Ningún P1 elimina un criterio histórico P0. Incluir identificadores en commits/informes según convenciones vigentes.

### Secuencia de ejecución (sprints por resultados, no fechas prometidas)

| Hito | Alcance | Salida verificable |
|---|---|---|
| A — Consolidación | Importar spec, reconciliar roadmap/ADR, inventario de implementación y procedencia Git | Mapa reutilizar/ampliar/nuevo/bloqueado; baseline de fuentes revisada; no push |
| B — Shell y Hub | UI-01/02/03/04/05/09, contratos de pane/documento | Hub y composer dual, menús, navegación y regresiones de terminal; conservar R3 |
| C — Revisión nativa | G3-07, UI-10/12 | File Explorer y Code Viewer de lectura, Git Changes, diff unified/split/expand, presets y tests reales locales autorizados |
| D — Integración OpenCode | G3-03/04/05, UI-06/08/11, G3-06 | Laboratorio y matriz efectiva, handshake real, streaming, cancelación, terminal simultánea; requiere seguridad/autorización |
| E — Codex y paridad | G3-02, UI-06/07/08/11 y notificaciones | Segundo adaptador reutilizando chat; auth y capacidades verificadas; sin duplicar motor |
| F — Gate v0.3 | G3-08 + deuda heredada | Suite, smoke físico, galería real, rendimiento, permisos, procedencia, aprobación propietario |

B y C pueden desarrollarse en paralelo tras A con interfaces compartidas; D avanza por separado solo cuando sus prerrequisitos se satisfagan. No detener B/C esperando D ni presentar fixtures como D completo. No iniciar E antes de D salvo una futura decisión explícita documentada. No iniciar G4.

### Baseline de evidencia a conservar

- G2-CTRL-C: 30/30 repeticiones del fixture nuevo, 12/12 comparación; causa histórica no confirmada. No sustituye pruebas físicas del gate.
- G3: 91 pruebas principales y 4 optativas en corrida anterior. Revisión posterior: formato, regresión dirigida Markdown y Clippy app aprobados; suite completa de snapshot más reciente no acreditada.
- Snapshot local de 152 entradas, candidato del 13/12/2026, 19 170 304 bytes, SHA-256 `B71F729476FFE28591159CF27107861E8B49C1DE34AACD255A8CA6621D8F5C5D`, build 269.4 s, scan local sin detección reportada, no ejecutado. No autoriza nuevo candidato. Git sin commit inicial según informe; no inventar historial.
- Kit Windows y paquete de fuentes preparados. Contraste independiente, 13 escenarios de permisos (separar symlink/junction), handshake, inferencia, capturas reales y apertura del candidato BLOCKED. Aprobaciones positivas deshabilitadas. Conservar [informe](reports/G3-VALIDATION-UNBLOCK.md) y [matriz](reports/G3-OPENCODE-LIVE-INTEGRATION.md).
- G1/G2, aceptación visual R3, IME/DPI, regresiones físicas, FPS y p95 de presentación, SEC-G1-001 siguen pendientes según evidencia aplicable. No cerrar por recompilación o escaneo local. Auditoría offline no equivale a consulta actualizada.

### Evidencia y controles de entrega

Registrar por tarea: archivos, resultado implementado vs probado, tests y exit codes, dependencias/lockfile, regresiones, decisiones, límites y hashes. Mantener matriz manual G3 con PASS/FAIL/BLOCKED/NOT TESTED y evidencia original. Capturas reales `reports/evidence/g3-ui/` conforme a Master Spec; separar fixtures de proveedor real. Para código usar fmt, check all targets, Clippy estricto, suite locked, pruebas optativas autorizadas, build release Windows x64, audit/deny según entorno/autorización. No repetir sin cambios relevantes. Mantener historial de fallos. Ningún release se abre sin criterio SEC-G1-001 y autorización específica; consulta externa y herramientas requieren autorización aplicable. No restaurar cuarentena, excluir ni desactivar Defender. Gate final requiere evidencia y decisión del propietario, no simplemente número de pruebas.

### Extensión G3 — Intelligence Foundation (15/12/2026)

La decisión de producto excluye integración directa de Command Code. Consultar [Intelligence Master Spec](RYFTCODE-INTELLIGENCE-MASTER-SPEC.md) y ADR propuesto `adr/PROPOSED-independent-intelligence.md`. Mantener UI/UX Master Spec y R5. Informe R4 acredita 107 pruebas principales y 4 optativas, 20 ConPTY en fixture y release SHA-256 `4930A22A5B72B892F415EAC6C2EBB5F9DD421C823E473753421C6CB3AB4F2E8E`, sin aceptación visual autorizada de ese hash. No hay informe R5 nuevo disponible. Preservar G3-05b/05c/07a del roadmap local. Estas tareas son auxiliares P1 nuevas; podrán diferirse mediante aprobación documentada sin relajar criterios históricos de G3-08. No anticipar G4.

| ID auxiliar | Padre | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|---|
| G3-I01 | G3-01/04 | Contratos existentes, spec y ADR | Fronteras del runtime propio | Inventario real, tipos de scope/capabilities/eventos/errores, sin ejecución ni dependencias de Command Code |
| G3-I02 | G3-01/05 | G3-I01 + storage G2 | Memory explícita local | Migración aditiva, CRUD/CAS, scopes, conflictos y búsqueda; sin transcripciones ni autoaprendizaje |
| G3-I03 | G3-04/05 | G3-I01 | Plan/Context/Evals contracts | Manifest de contexto, tipos de criterios/evidencia, tests sintéticos; sin envío de prompts ni scheduler autónomo |
| G3-I04 | G3-05 | G3-I02, R5 tokens y settings | Memory UI | Crear/editar/desactivar/borrar/filtrar y preview local, errores reales, persistencia probada; no sidebar nuevo permanente |

Orden inmediato: completar R5 y tareas G3 existentes; importar spec y ejecutar I01. I02/I03 sólo si independientes y no retrasan R5, validación OpenCode ni gate; I04 después de I02. No abrir o enviar prompts por defecto. Sin nuevos proveedores comerciales. Mantener seguridad, revisión de procedencia y autorización por candidato.

## G4 — Orchestrator v0.4 / RyftCode Intelligence (ampliación propuesta, NO autorizada)
| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G4-01 | G3-08 | DAG y estados | Validar ciclos y dependencias; tests unit/property |
| G4-02 | G4-01 | Scheduler acotado | Límites global/proyecto/proveedor, cancelación, retry solo idempotente, errores propagados |
| G4-03 | G4-02 | Perfiles y asignación | Roles con alcance y capabilities; sin afirmar sandbox; configuración validada |
| G4-04 | G4-02,03 | Aislamiento de cambios | Worktree por escritura, evitar escritores concurrentes, aprobar integración humana |
| G4-05 | G4-04 | Vista y revisión | Dependencias y resultados observables, cancelar, revisar diff/pruebas; presupuesto solo si real |
| G4-06 | G4-05 | Gate Orchestrator | Fixture end-to-end con dependencias, falla/cancelación, revisión y evidencia |

### Subtareas propuestas G4-I · runtime propio e inteligencia

Conservar G4-01 a G4-06, DAG/scheduler/perfiles/worktrees/revisión y gate. Los nuevos IDs son auxiliares, no renumeran tareas oficiales. La decisión del 15/12 autoriza preparar G3, **no iniciar G4**. Los criterios P0 de extensión pasan a ser obligatorios sólo cuando el propietario apruebe formalmente la ampliación de G4. G4-I01–I04 pueden avanzar en paralelo a DAG cuando se autorice, respetando dependencias. Si G3-I01–I04 se difieren, completar los prerrequisitos al iniciar G4. No poner en marcha herramientas reales mientras falten permisos efectivos o aislamiento.

| ID | Hito | Depende | Prioridad propuesta | Entrega verificable |
|---|---|---|---|---|
| G4-I01 | A | G3-08 + autorización G4 + G3-I01 | P0 | Tool registry, schemas y validators, Guard deny-default; tests de scope, grants y corrupción |
| G4-I02 | A | I01 + servicios G3-07 | P0 | Herramientas de lectura fs/git, resultados parciales, límites, Windows paths y carreras; cero escapes en corpus |
| G4-I03 | A | I01 | P0 | Gateway y MockModel, streaming, errores y uso; provider real único opt-in con auth oficial y cancelación |
| G4-I04 | A | I02,I03 + G3-I03 | P0 | Loop propio read-only, context manifest, budgets y verificación; E2E sintético y real aislado autorizado |
| G4-I05 | B | I04 + aislamiento comprobado | P0 | Tool recovery conservador, patch/create CAS, process supervisor, grants y recuperación de efecto incierto |
| G4-I06 | B | I04 + G3-I02 | P0 | Memoria adaptativa por propuestas, scope, evidencia y revisión humana; cero fugas entre proyectos |
| G4-I07 | C | G4-01/02/03 + I04 | P0 | Goals, Plan Review y Team contracts; DAG, mensajes, presupuesto, evidencia, cancelación |
| G4-I08 | C | G4-04 + I05/I07 | P0 | Checkpoints/forks de cambios, revisión/restore con CAS y consentimiento, sin pérdida de dirty tree |
| G4-I09 | C | G4-05 + I06/I07/I08 | P0 | UI nativa contextual de Teams/Goals/Memory/Plan, tareas supervisadas, no métricas falsas |
| G4-I10 | D | I01/I04 | P1 | Agent Skills discovery/carga controlada y MCP cliente opt-in con allowlists y schemas; hooks declarativos |
| G4-I11 | Gate | I01–I09 + G4-05 | P0 | Corpus de evals, comparación misma tarea/modelo, pruebas adversariales, E2E, seguridad y performance; I10 o diferimiento aprobado |

Cuando se apruebe la extensión, G4-06 incorpora I11 sin eliminar sus criterios originales. Si se mantiene el alcance histórico, registrar decisión explícita sobre qué nuevas tareas se difieren; no presentar el runtime propio como terminado. Ninguna nueva dependencia debe permitir saltarse G3-08.

## G5 — Production v1.0
| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G5-01 | G4-06 | Windows release | x64 nativo, smoke en versiones soportadas, clean install/uninstall, sin admin por defecto |
| G5-02 | G4-06 | macOS/Linux | Native PTY, pruebas en sistemas reales, CI por OS; no anunciar plataforma no validada |
| G5-03 | G5-01,02 | Rendimiento | Baseline reproducible, 20 PTY objetivo, límites RAM/CPU, p95, recursos hijos separados |
| G5-04 | G5-01,02 | Seguridad y suministro | Audit/deny, SBOM, licencias/avisos, threat model, corrección de findings, no secretos |
| G5-05 | G5-04 | Empaquetado | Instaladores nativos, firma si certificados disponibles, hashes, sin updater inseguro |
| G5-06 | G5-03,05 | Documentación y release gate | Guías usuario/dev, soporte real, limitaciones, marca/licencia propia autorizadas antes de publicación |

### G5 — adenda de calidad para Intelligence (propuesta)

Dentro de G5-03/04/06, medir overhead con runtime deshabilitado y habilitado, coste/tokens por tarea, memoria, seguridad de herramientas, privacidad y export/delete. SBOM y licencias incluidas; pruebas reales en plataformas anunciadas. No distribuir funciones bloqueadas como operativas. No habilitar auto-updates o telemetría sin revisión independiente.

## G6 — Advanced Intelligence (propuesta futura, sin autorización)

| ID auxiliar propuesto | Dependencia | Alcance |
|---|---|---|
| G6-I01 | G5-06 + autorización | Clasificador de preferencias propio, corpus consentido y evals; embeddings locales opcionales |
| G6-I02 | G5-06 + autorización | Routing modelos, optimizaciones de caché/compactación medibles, routing por capacidades |
| G6-I03 | G5-06 + autorización | SDK de extensiones, hooks ejecutables aislados, CLI headless y automatizaciones controladas |
| G6-I04 | G5-06 + autorización | Visual Quality Engine, multimodal, artifacts, navegador externo e importaciones |
| G6-I05 | G5-06 + autorización y threat model | Remote/Cloud opcional; autenticación, cifrado y revocación; decisión comercial independiente |

No exigir G6 para v1.0. No entrenar LLM fundacional como requisito. Estas propuestas no son compromiso de entrega ni funcionalidades actuales.

## Comandos de control (después de fijar dependencias)
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked`; `cargo build --workspace --release --locked`; `cargo audit`; `cargo deny check`. Adaptar features/plataforma según ADR y reportar exactamente qué se ejecutó. No instalar globalmente sin permiso. Tests de proveedores externos son opt-in. CI no sustituye smoke gráfico real. No marcar una funcionalidad como lista solo por tener UI.

## Pospuesto deliberadamente
Daemon e IPC/reconexión a procesos vivos, remote/SSH, cloud, extensiones SDK, auto-updater y sandbox fuerte de OS/VM requieren diseño y aprobación independientes. No bloquear MVP por estas funcionalidades.

La preparación histórica de contratos de G3 se conserva en la versión anterior del roadmap y ADR 0005. La sección G3 actual integra sus decisiones sin modificar gates históricos.
