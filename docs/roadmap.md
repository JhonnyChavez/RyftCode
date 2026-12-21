# RyftCode — Roadmap ejecutable v1.0

Cada fila es una tarea verificable con dependencias por ID. Los gates previos deben aprobarse y el propietario debe autorizar la siguiente fase, salvo una transición administrativa condicionada expresamente documentada. P0 es obligatorio para el gate. P1 se puede diferir con aprobación documentada. Consultar `progress.md` para el estado y los resultados medidos.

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

El propietario autorizó el desarrollo de G3 con **GO CONDICIONADO administrativo**; G1 y G2 siguen técnicamente **PENDING**. G2-UI-R3 está compilada y pendiente de aceptación visual; G2-CTRL-C conserva 30/30 ejecuciones satisfactorias; SEC-G1-001 continúa **OPEN**. La autorización no permite por sí misma ejecutar nuevos binarios, consultar modelos externos, usar herramientas de agentes ni realizar operaciones destructivas. G4 y G5 no están autorizados. [ADR 0005](adr/0005-g3-conditioned-transition.md).

La secuencia efectiva es G3-01 → G3-03 → G3-04 → G3-05 → G3-02 → G3-07; G3-06 se desarrolla cuando sus dependencias estén disponibles y G3-08 cierra el gate. La dependencia histórica de G3-01 y G3-07 en G2-10 queda condicionada para desarrollo, no eliminada como requisito de aceptación. El primer hito es una integración vertical real y autorizada de OpenCode ACP con conversación GPUI, streaming, eventos, cancelación, terminal PowerShell independiente, pestañas y cierre seguro. Las pruebas deterministas no sustituyen esa integración.

Desde el 14 de diciembre de 2026, G3-05a/b/c y la revisión de solo lectura de G3-07 y G3-07a/b pueden desarrollarse en paralelo al hito OpenCode. G3-05e puede integrar los paneles disponibles sin iniciar agentes automáticamente; la aceptación del preset con conversación real sigue sujeta a G3-05d. La excepción de desarrollo conserva G3-02 después del hito OpenCode y mantiene las dependencias originales para worktrees y para la aceptación G3-08. [Decisión](adr/0005-g3-conditioned-transition.md) · [Estado de revisión nativa](reports/G3-NATIVE-CODE-REVIEW.md).

| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G3-01 | G2-10 condicionado | AgentAdapter y capabilities | Operaciones Unsupported explícitas, modelos/status/cancelación según capacidades; contratos independientes del proveedor, límites, correlación y estados separados |
| G3-03 | G3-01 | OpenCode ACP | SDK/compatibilidad real por proveedor, negociación, adapters requeridos y sin acceso global; transporte dedicado, pruebas deterministas y validación real autorizada |
| G3-04 | G3-01,03 | Eventos, runs y aprobaciones | IDs correlacionados, decisiones únicas, timeout no autoriza, métricas N/A si no existen; capa independiente del proveedor |
| G3-05 | G3-03,04 | Timeline y conversaciones nativas | Composer separado de PTY, no doble ejecución, tool calls/diffs/eventos reales; streaming, cancelación y primer hito vertical OpenCode |
| G3-02 | G3-01,05 | Codex App Server | Proceso stdio dedicado, framing/IDs/timeouts/límites; mock JSON-RPC bidireccional; esquema fijado; reutilizar eventos y conversación; requisito obligatorio del gate |
| G3-07 | G2-10 condicionado, G3-02 | Git Worktrees y diff | Args explícitos, repo temporal en tests, opt-in, preservar dirty worktree, sin push/merge automático |
| G3-06 | G3-04 | Notificaciones | Eventos reales, sin datos sensibles por defecto, preferencias locales; separados de eventos PTY |
| G3-08 | G2-10, G3-01,02,03,04,05,06,07 | Gate Intelligence | Tests de protocolos y seguridad, integración opt-in real por proveedor y capacidades verificadas; Codex y OpenCode obligatorios, sin aprobar gates pendientes por inferencia |

Subtareas formales, sujetas a los criterios y dependencias de su tarea principal:

| ID | Depende | Subtarea | Criterio de aceptación |
|---|---|---|---|
| G3-05a | G3-01 | Mixed Workspace | Pane tree mixto compatible con G2, identidades independientes, persistencia sin arranque automático; cerrar vistas no termina procesos ni conversaciones |
| G3-05b | G3-05a | File Explorer | Árbol nativo con carga perezosa, búsqueda y apertura de archivos dentro de límites autorizados |
| G3-05c | G3-05a,05b | Code Viewer | Visor nativo inicialmente de solo lectura con líneas, resaltado, selección, copia y búsqueda |
| G3-07a | G3-07,05c | Diff Viewer | Vista unified y side by side, navegación de hunks y colapso de líneas sin cambios |
| G3-05d | G3-03,04,05a | Conversation Composer | Prompts reales solo con adaptador funcional; controles según capacidades verificadas, sin envío automático a TUI |
| G3-05e | G3-05a,05d | Coding Layout | Conversación, terminal y vistas disponibles coexistentes; cambiar layout conserva sesiones |
| G3-07b | G3-05a,07a | Review Layout | Revisión nativa de cambios y diffs sin reiniciar sesiones |

### Backlog UI/UX integrado

La [especificación maestra](RYFTCODE-UI-UX-MASTER-SPEC.md) define la aceptación visual. [ADR 0006](adr/0006-g3-ui-workstream.md) documenta la autorización de los hitos A/B/C y la reconciliación de dependencias. Los IDs auxiliares no cambian las subtareas oficiales ni sus gates.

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

**G3-UI-R4 · PENDING.** Refinamiento transversal de G3-UI-01 a G3-UI-12 con Hub unificado, franja de aplicación de 40 px, menús en cascada, compositor compacto y revisión con pestañas junto a conversación. Se conserva el chrome de Windows. La aceptación gráfica, los catálogos negociados y los criterios pendientes del Coding Workspace siguen en sus IDs vigentes. [Auditoría visual y matriz de aceptación](reports/G3-UI-R4-VISUAL-FIDELITY.md).

**G3-UI-R5 · PENDING.** Prioridad P0 en G3-UI-01/02/03/04. Hub con búsqueda integrada, acceso único de cuadrícula y preferencia lateral aislada por contexto. Barra unificada optativa con recuperación por decoración de Windows. La validación física, el contraste del candidato y las tareas restantes de G3-UI-10 conservan sus criterios previos. [Informe R5](reports/G3-UI-R5-NATIVE-SHELL.md).

### G3-UX-R6 · Experiencia de producto

R6.0 entrega auditoría, propuesta de especificación y matriz de preferencias. El propietario aprobó la dirección visual de las cuatro propuestas y autorizó R6.1–R6.4. La matriz física y la aprobación final siguen PENDING. R6.5–R6.7 conservan sus dependencias y alcance. Estas entregas auxiliares refinan las tareas vigentes y conservan el gate G3-08, las prioridades de R5/Memory y la secuencia de ADR 0005. [Auditoría](reports/G3-UX-R6-AUDIT.md) · [Propuestas](reports/G3-UX-R6-IMPLEMENTATION.md)

| ID auxiliar | Tareas relacionadas | Entrega |
|---|---|---|
| G3-UX-R6.0 | G3-UI-01 a G3-UI-12 | Auditoría, navegación, matriz, propuesta visual y revisión de propietario |
| G3-UX-R6.1 | G3-UI-02/03/09/10 | Tokens y componentes GPUI reutilizables |
| G3-UX-R6.2 | G3-UI-01/02/03/04 | Shell, Hub, inicio y navegación |
| G3-UX-R6.3 | G3-05a/b/c, G3-07a/b, G3-UI-10/12 | Toolbar, Changes, visores y terminal inferior |
| G3-UX-R6.4 | G2-08, G3-UI-09 | Settings y backend existente |
| G3-UX-R6.5 | G3-03/04/05d, G3-UI-05/06/07/08/10 | Conversation y oferta de capacidades negociadas |
| G3-UX-R6.6 | G3-I04 y G3-UI-11 | Memory y Context según datos reales. Skills sigue en G4-I10 y MCP sujeto a su alcance. |
| G3-UX-R6.7 | G3-08 | Pruebas comparables y aceptación UI en la ventana autorizada |

**Product Experience · R6.1–R6.7 PENDING.** Release Windows x64, 130 pruebas principales, cuatro optativas y 32 capturas locales del hash autorizado. La matriz registra el fallo de Escape en Review, las verificaciones físicas abiertas y la aceptación visual pendiente. Proveedores, MCP y Skills mantienen sus dependencias. [Informe](reports/G3-UX-R6-PRODUCT-EXPERIENCE.md).

### Intelligence Foundation · Extensión condicionada de G3

La [especificación Intelligence](RYFTCODE-INTELLIGENCE-MASTER-SPEC.md) complementa UI/UX. [ADR 0007](adr/0007-independent-intelligence.md) ratifica implementaciones originales en Rust y excluye integrar Command Code. G3-I01–I04 son auxiliares P1 y preservan los requisitos de G3-08. R5 y OpenCode primero, Codex App Server después. La [propuesta consolidada](ROADMAP-INTELLIGENCE-CONSOLIDADO.md) conserva la procedencia del cambio.

| ID auxiliar | Padre | Depende | Criterio de aceptación |
|---|---|---|---|
| G3-I01 | G3-01/04 | Contratos existentes | Alcance, identidades, efectos, política, errores, evidencia y presupuesto. Sin ejecución. |
| G3-I02 | G3-01/05 | G3-I01 y storage G2 | Memoria local explícita, migración aditiva, alcance exacto, CRUD/CAS, conflictos y búsqueda. |
| G3-I03 | G3-04/05 | G3-I01 | Plan, manifiesto de contexto y evaluación de evidencia sintética, sin ejecución ni envío. |
| G3-I04 | G3-05 | G3-I02 y Settings R5 | Crear, editar, activar, desactivar, filtrar, previsualizar y borrar. Confirmar persistencia, errores y foco en la ventana autorizada. |

[Resultados y criterios pendientes](reports/G3-INTELLIGENCE-FOUNDATION.md).

**Consolidación r1.1 · G3-05/07/08.** Revisar procedencia del árbol Git actual, aplicar correcciones puntuales, preparar fuentes para contraste independiente y mantener la matriz física R5/Memory y OpenCode. Conservar el alcance condicionado y la secuencia de ADR 0005. La [decisión de interoperabilidad](adr/0008-skills-interoperability.md) y la sección 15 de la especificación asignan los refinamientos futuros a sus IDs existentes. [Informe de integración](reports/G3-INTELLIGENCE-R2-INTEGRATION.md).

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

## G4 — Orchestrator v0.4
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
| G4-I10 | D | I01/I04 | P1 | Gestor nativo interoperable con skills.sh y Agent Skills. Importación revisada, carga contextual y gestión local. MCP opt-in con allowlists, esquemas y hooks declarativos. |
| G4-I11 | Gate | I01–I09 + G4-05 | P0 | Corpus de evals, comparación misma tarea/modelo, pruebas adversariales, E2E, seguridad y performance; I10 o diferimiento aprobado |

Cuando se apruebe la extensión, G4-06 incorpora I11 sin eliminar sus criterios originales. Si se mantiene el alcance histórico, registrar decisión explícita sobre qué nuevas tareas se difieren; no presentar el runtime propio como terminado. Ninguna nueva dependencia debe permitir saltarse G3-08.

### Refinamientos de ingeniería e interoperabilidad (15/12/2026)

La revisión 1.1 de Intelligence Master Spec §15 amplía criterios dentro de IDs existentes, no crea gates nuevos. Se conserva ADR 0007: Command Code no es dependencia; skills.sh es el ecosistema de habilidades externo. G3-I01–I03 tienen PASS automatizado y G3-I04 aceptación física BLOCKED según Intelligence Foundation (122+4 pruebas históricas; sin release integrado nuevo). No reimplementar ni confundir con aceptación de G3.

| Padre existente | Refinamiento | Evidencia / alcance |
|---|---|---|
| G3-08 y G3-05/07 | Consolidación de procedencia, CI independiente y regresiones | Revisión de HEAD y árbol local, manifiesto, pruebas dirigidas a Unicode/scroll/restore/cancel; no upload/commit/run sin autorización; R5+Memory y OpenCode pendientes |
| G4-I02 | File Intelligence | Índice derivado incremental dirty tree, scope y revisiones, búsqueda textual primero; embeddings futuros sujetos a evaluación |
| G4-I03 | Gateway | Capacidades, auth y streaming verificados; payload/usage/coste con límites y N/A |
| G4-I04 | Agent Host/Lazy Runtime/Journal | ADR comparativo hijo vs librería, inicio diferido, IPC acotado, caída y replay sin ejecución |
| G4-I06 | Decision Engine | Reglas primero, clasificación/abstención y propuestas de memoria revisables; no autoridad de permisos |
| G4-I07 | Continuation Engine | Continuidad opt-in con evidencia y presupuesto; stop al cancelar/esperar/no progreso |
| G4-I08 | Recuperación | Journal transaccional, checkpoint/CAS, sin reejecución ciega |
| G4-I09 | Workbench | Vistas contextuales sobre paneles existentes; no otro rediseño |
| G4-I10 | Skills.sh | Catálogo externo, import local/URL aprobada, manager GPUI, SKILL.md, revisión por digest, offline; sin catálogo propio ni dependencia Node obligatoria; API OIDC por validar |
| G4-I11 | RyftCode Bench | Corpus propio, evidencia independiente, comparaciones reproducibles y pruebas de seguridad |
| G5-01/03/04/05/06 | Release Engineering | Paquetes nativos, firma, SBOM, procedencia, rollback compatible, soporte; updater sólo tras aprobación |
| G6-I01/I02 | Investigación | Clasificador propio, embeddings/optimización medidos, no pesos ni servicios Command Code |

Los refinamientos G4–G6 siguen propuestos para sus fases. Autorización de la dirección documental no es GO de ejecución. G3 no espera el desarrollo de Skills.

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


