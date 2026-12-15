# RyftCode — Roadmap ejecutable v1.0

Backlog inicial, no implementación realizada. Cada fila es una tarea verificable. Dependencias por ID; todos los gates previos deben aprobarse y el propietario debe autorizar el siguiente. No es una estimación temporal. Prioridad P0 obligatoria para el gate; P1 se puede diferir solo con aprobación documentada. Actualizar estado y evidencia en progress.md. Los benchmarks son objetivos, no promesas. El spike G0 puede crear código reutilizable; G1 lo endurece, no lo reescribe por rutina.

## G0 — Spike bloqueante (v0.1 candidato)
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
| G0-09 | G0-07,08 | QA, rendimiento y revisión | Tests, baseline de RAM/CPU/latencia/arranque, estrés de sesiones, licencias y findings con evidencia o NOT RUN |
| G0-10 | G0-09 | Gate ADR y reporte | GO solo con núcleo real validado en Windows; limitaciones explícitas, comandos y reproducibilidad; NO-GO/PENDING si no se valida |

## G1 — Foundation v0.1
| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G1-01 | G0-10 | Tipos core y contratos | IDs de proyecto/sesión/pane/tab, estados de proceso y task separados; unit tests |
| G1-02 | G1-01 | Runtime y supervisor robustos | Handles, eventos ordenados por sesión, cancelación, errores recuperables; UI nunca bloqueada |
| G1-03 | G1-01 | Theme y chrome nativo | Tokens centralizados, logo provisional, tipografía, ventana y foco con contraste |
| G1-04 | G1-02,03 | TerminalView real | Input, scrollback limitado, copy/paste, Unicode, selección, search/jump; fixture TUI |
| G1-05 | G1-02,03 | PaneTree, tabs y splits | Layout arbitrario acotado, resize, foco, mover sin reiniciar proceso, un escritor por sesión |
| G1-06 | G1-04,05 | Ciclo de vida y shortcuts | Close pane no mata implícitamente; cierre app confirmado; teclas respetan TUI; OSC52 bloqueado |
| G1-07 | G1-06 | QA Foundation | Smoke nativo, tests de regresión, build release, README y evidencia; gate del propietario |

## G2 — Agent Manager v0.2 (MVP de producto)
| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G2-01 | G1-07 | SQLite y TOML | Migraciones transaccionales, config validada, paths OS, instancia única, sin secretos |
| G2-02 | G2-01 | Proyectos y bienvenida | Abrir carpeta local, canonicalización, recientes, errores accesibles, confianza para agentes |
| G2-03 | G2-01 | Restaurar layout | Layout validado y versionado, sesiones interrumpidas tras reinicio, no reejecución automática |
| G2-04 | G2-02 | Detección de shells/agentes | PATH/override, versión con timeout, PowerShell/CMD/WSL si presentes, launchers Windows seguros |
| G2-05 | G2-04 | New session | Ejecutar CLI original por PTY real; proveedor no instalado se informa; no autenticar por usuario |
| G2-06 | G2-03,05 | Sidebar y búsqueda | Agrupar por proyecto, filtros reales, status de tarea Unknown sin evidencia, tiempos reales |
| G2-07 | G2-03,05 | Archive | Guardar metadatos, búsqueda, reanudar solo cuando soporte; borrar historial no borra proyecto |
| G2-08 | G2-01,06 | Settings y Command Palette | Tema/fuentes/shortcuts/perfiles persistentes, navegación teclado, opciones unsupported visibles |
| G2-09 | G2-06,07,08 | UX y seguridad | Empty/error states, DPI, contraste, logs rotados, transcripts off, no autoaprobación |
| G2-10 | G2-09 | Gate MVP | E2E de dos proyectos, varios agentes/PTY, restore y cierre; build y pruebas; autorización siguiente |

## G3 — Agent Intelligence v0.3
| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G3-01 | G2-10 | AgentAdapter y capabilities | Operaciones Unsupported explícitas, modelos/status/cancelación según capacidades |
| G3-02 | G3-01 | Codex App Server | Proceso stdio dedicado, framing/IDs/timeouts/límites; mock JSON-RPC bidireccional; esquema fijado |
| G3-03 | G3-01 | ACP | SDK/compatibilidad real por proveedor, negociación, adapters requeridos y sin acceso global |
| G3-04 | G3-02 | Eventos, runs y aprobaciones | IDs correlacionados, decisiones únicas, timeout no autoriza, métricas N/A si no existen |
| G3-05 | G3-04 | Timeline estructurada | Composer separado de PTY, no doble ejecución, tool calls/diffs/eventos reales |
| G3-06 | G3-04 | Notificaciones | Eventos reales, sin datos sensibles por defecto, preferencias locales |
| G3-07 | G2-10 | Git Worktrees y diff | Args explícitos, repo temporal en tests, opt-in, preservar dirty worktree, sin push/merge automático |
| G3-08 | G3-03,05,06,07 | Gate Intelligence | Tests de protocolos y seguridad, integración opt-in real por proveedor y capacidades verificadas |

## G4 — Orchestrator v0.4
| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G4-01 | G3-08 | DAG y estados | Validar ciclos y dependencias; tests unit/property |
| G4-02 | G4-01 | Scheduler acotado | Límites global/proyecto/proveedor, cancelación, retry solo idempotente, errores propagados |
| G4-03 | G4-02 | Perfiles y asignación | Roles con alcance y capabilities; sin afirmar sandbox; configuración validada |
| G4-04 | G4-02,03 | Aislamiento de cambios | Worktree por escritura, evitar escritores concurrentes, aprobar integración humana |
| G4-05 | G4-04 | Vista y revisión | Dependencias y resultados observables, cancelar, revisar diff/pruebas; presupuesto solo si real |
| G4-06 | G4-05 | Gate Orchestrator | Fixture end-to-end con dependencias, falla/cancelación, revisión y evidencia |

## G5 — Production v1.0
| ID | Depende | Tarea | Criterio de aceptación |
|---|---|---|---|
| G5-01 | G4-06 | Windows release | x64 nativo, smoke en versiones soportadas, clean install/uninstall, sin admin por defecto |
| G5-02 | G4-06 | macOS/Linux | Native PTY, pruebas en sistemas reales, CI por OS; no anunciar plataforma no validada |
| G5-03 | G5-01,02 | Rendimiento | Baseline reproducible, 20 PTY objetivo, límites RAM/CPU, p95, recursos hijos separados |
| G5-04 | G5-01,02 | Seguridad y suministro | Audit/deny, SBOM, licencias/avisos, threat model, corrección de findings, no secretos |
| G5-05 | G5-04 | Empaquetado | Instaladores nativos, firma si certificados disponibles, hashes, sin updater inseguro |
| G5-06 | G5-03,05 | Documentación y release gate | Guías usuario/dev, soporte real, limitaciones, marca/licencia propia autorizadas antes de publicación |

## Comandos de control (después de fijar dependencias)
`cargo fmt --all -- --check`; `cargo clippy --workspace --all-targets --locked -- -D warnings`; `cargo test --workspace --locked`; `cargo build --workspace --release --locked`; `cargo audit`; `cargo deny check`. Adaptar features/plataforma según ADR y reportar exactamente qué se ejecutó. No instalar globalmente sin permiso. Tests de proveedores externos son opt-in. CI no sustituye smoke gráfico real. No marcar una funcionalidad como lista solo por tener UI.

## Pospuesto deliberadamente
Daemon e IPC/reconexión a procesos vivos, remote/SSH, cloud, extensiones SDK, auto-updater y sandbox fuerte de OS/VM requieren diseño y aprobación independientes. No bloquear MVP por estas funcionalidades.
