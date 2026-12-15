# RyftCode — Arquitectura técnica v1.0

Fecha: 2026-12-09 · Estado: propuesta de ingeniería para prototipo, no implementación validada.
Complementa `RYFTCODE-BRAND-v1.1.md` y `RYFTCODE-UI-UX-v1.0.md`. Es la base del futuro prompt maestro y roadmap, no una autorización para implementar todas las versiones de una vez.

## 1. Objetivo y decisiones

RyftCode es una terminal nativa de escritorio local-first para shells y agentes de programación, con sesiones concurrentes, agrupación por proyecto y estados verificables. Windows x64 primero (Windows 11 y Windows 10 22H2 si las dependencias y pruebas lo permiten); macOS y Linux mediante interfaces de plataforma y CI. No prometer soporte hasta probarlo; Windows 10 fuera de soporte general requiere advertencia y actualizaciones de seguridad aplicables. Sin WebView, Electron, backend HTTP local, contenedores ni cuenta RyftCode obligatorios. Agentes externos pueden requerir red, runtime, suscripción y autenticación propios. Azeret Mono (terminal, marca, código), Inter (UI), JetBrains Mono alternativa; #080808 y #FF5722; conservar especificación visual.

Decisiones:
- ADR-001: monolito modular nativo con Cargo Workspace, no microservicios.
- ADR-002: GPUI/GPUI Kit + Alacritty como combinación candidata principal; validar antes de construir UI completa. GPUI Kit es opcional si sus componentes o dependencias no encajan. No combinar dos versiones incompatibles de GPUI. Winit + WGPU es alternativa arquitectónica si la prueba fracasa; Softbuffer es otra ruta CPU, no un fallback automático de GPUI.
- ADR-003: Alacritty TTY y EventLoop como primer candidato PTY; `portable-pty` solo si el spike justifica reemplazar el transporte. No ejecutar dos lectores/loops sobre el mismo PTY. Mantener emulación Alacritty y abstracción de transporte separadas.
- ADR-004: dos modos de integración, PTY/TUI real y protocolo estructurado. No lanzar ambos para la misma tarea por defecto.
- ADR-005: un proceso de aplicación inicialmente, sin daemon. Restaurar layout/metadatos no equivale a restaurar procesos vivos. Cierre explícito de procesos. Daemon e IPC autenticado futuro.
- ADR-006: SQLite local para datos mutables, TOML para preferencias editables/tema, credenciales en almacén del sistema o proveedor. Transcripciones desactivadas por defecto.
- ADR-007: ejecución paralela manual primero; worktrees y orquestación DAG después de validar adaptadores.
- ADR-008: dependencias y toolchain fijados tras spike, auditoría licencias (incluidas transitivas), Cargo.lock versionado. No copiar código GPL del editor Zed ni asumir que toda su base tiene la licencia de GPUI. Decisión de licencia propia pendiente.

## 2. Stack y dependencias candidatas

| Necesidad | Elección | Nota |
|---|---|---|
| Lenguaje | Rust stable si compatible; toolchain exacto | Si GPUI exige nightly, fijar fecha y justificar |
| UI | GPUI + GPUI Kit | Usar GPUI que reexporta Kit o una pareja comprobada |
| Emulación | alacritty_terminal | Grid, VT/ANSI, scrollback, modos; no es renderer |
| Transporte PTY | Alacritty tty/event_loop | ConPTY Windows, Unix PTY; alternativa portable-pty |
| Runtime | tokio, tokio-util | canales acotados, cancelación, procesos; no bloquear UI |
| Datos | rusqlite bundled si compatible | SQLite, migraciones SQL, writer dedicado |
| Config | serde, serde_json, toml, directories | config local versionada y validada |
| Identificadores / fechas | uuid, time | UTC persistido; tiempo monotónico para duraciones |
| Errores / logs | thiserror, anyhow (borde app), tracing, tracing-subscriber | redacción y rotación |
| Credenciales | keyring o API nativa | validar backend por plataforma; no fallback plaintext |
| Git | Git CLI inicialmente | rutas y args explícitos, no shell interpolation |
| Agentes | Codex App Server, SDK Rust oficial ACP | negociar capacidades; fijar versiones de protocolos |
| Tests | cargo test, proptest, fixtures, criterion (cuando útil) | E2E nativo Windows |
| Suministro | cargo deny, cargo audit | licencias, vulnerabilidades, fuentes; SBOM en release |

No especificar versiones exactas no compiladas. Tras spike documentar versión, checksum/revisión, feature flags, MSRV, toolchain, comando de instalación, plataforma y resultados. Nunca usar git main flotante para releases. Investigar `gpui_terminal` como candidato de reutilización (licencia, dependencias, soporte Windows, API, controles de seguridad) y no como dependencia aprobada automáticamente.

## 3. Arquitectura y límites

```mermaid
flowchart TD
    UI[GPUI UI y renderer] --> APP[App: casos de uso y composición]
    APP --> CORE[Core: tipos, puertos, eventos]
    APP --> TERM[Terminal: emulación y PTY]
    APP --> AG[Agentes: adaptadores]
    APP --> STORE[Storage: SQLite y config]
    APP --> GIT[Git: worktrees y diffs]
    APP --> ORCH[Orquestador DAG posterior]
    TERM --> CORE
    AG --> CORE
    STORE --> CORE
    GIT --> CORE
    ORCH --> CORE
    TERM --> PLAT[Plataforma]
    AG --> PLAT
```

Core sin GPUI, SQLite, dependencias de proveedores ni detalles del SO. App posee la composición y casos de uso; UI recibe snapshots y despacha comandos sin acceder directamente a almacenamiento o procesos. Las implementaciones de puertos se inyectan desde App. Terminal renderer específico GPUI vive en UI (`terminal_view`) o módulo de integración gráfico separado, no en core de emulación. Sin dependencias circulares. No crear traits genéricos sin necesidad: usar interfaces solo en límites que requieran sustitución/pruebas.

### Cargo Workspace

```text
ryftcode/
  Cargo.toml
  Cargo.lock
  rust-toolchain.toml
  deny.toml
  AGENTS.md
  README.md
  crates/
    ryftcode-app/          # binario, composición, comandos
    ryftcode-core/         # IDs, modelos, eventos, puertos, política
    ryftcode-ui/           # GPUI, theme, workspace, terminal_view, settings
    ryftcode-terminal/     # Alacritty, PTY, snapshots y control
    ryftcode-platform/     # procesos, paths, clipboard/notificaciones seguras
    ryftcode-storage/      # SQLite, migraciones, config TOML
    ryftcode-agents/       # detección, PTY profiles, Codex, ACP
    ryftcode-git/          # posterior
    ryftcode-orchestrator/ # posterior
  assets/{brand,icons,fonts,themes}/
  docs/{brand.md,ui-ux.md,architecture.md,security.md,roadmap.md,adr/}
  tests/fixtures/
  benchmarks/
  scripts/
  packaging/{windows,macos,linux}/
  .github/workflows/
```

Crear crates cuando una fase los requiera, no esqueletos vacíos. Pruebas unitarias e integración en cada crate; `tests/fixtures` compartido para transcripts sintéticos y ejecutables de prueba; E2E en app o crate de tests.

## 4. Modelo de dominio

IDs independientes `ProjectId`, `SessionId`, `PaneId`, `TabId`, `RunId`, `ApprovalId`; UUID persistidos. `Project` directorio local, canonicalización con identidad de ruta específica de plataforma, no exigir Git. `Session` unidad de ejecución con tipo shell/agent, modo PTY/structured, proveedor opcional, cwd, perfil, fecha y proceso asociado solo en memoria. `Tab` grupo de paneles. `Pane` vista de sesión (un escritor por sesión por defecto); `PaneTree` hoja o división binaria con eje y proporción. `Run` tarea/turno de agente, no confundir con sesión; `Approval` solicitud del adaptador correlacionada a ID remoto y run. `AgentProfile` ejecutable, argumentos, entorno permitido, modelo si soportado, permisos efectivos. Tipos separados `ProcessStatus` (Starting, Running, Exited{code}, FailedToSpawn, Terminated, Disconnected) y `AgentStatus` (Unknown, Idle, Running, Thinking, WaitingForInput, WaitingForApproval, Completed, Failed, Cancelled, Disconnected). `Thinking` solo por evento real. Exit 0 no demuestra tarea completada.

Ejemplos de contratos conceptuales (no son API compilada):

```rust
pub enum PaneTree {
    Leaf { pane: PaneId, session: SessionId },
    Split { axis: Axis, ratio: f32, first: Box<PaneTree>, second: Box<PaneTree> },
}
pub enum SessionCommand {
    Start(SessionSpec),
    Write { id: SessionId, bytes: Vec<u8> },
    Resize { id: SessionId, cols: u16, rows: u16 },
    Interrupt(SessionId),
    Stop(SessionId),
    ForceKill(SessionId),
}
pub struct EventEnvelope {
    pub session: SessionId,
    pub seq: u64,
    pub event: SessionEvent,
}
```

Eventos de ciclo de vida, aprobación y cambios de layout no se descartan silenciosamente. Secuencia por sesión, no prometer orden global entre procesos. Estado autoritativo por sesión; snapshots de UI versionados; comandos reciben resultado/errores correlacionados. Evitar un único enum gigante para todos los módulos.

## 5. Terminal real y pipeline de renderizado

1. Validar cwd, shell/perfil y tamaño inicial calculado de fuente/viewport.
2. Crear PTY y proceso hijo en worker de I/O (Windows ConPTY; Unix PTY). Usar Alacritty event loop/TTY si la versión seleccionada encaja.
3. Los bytes de salida se procesan en orden en la máquina de estados Alacritty; preservar secuencias partidas entre lecturas. No pasar stdout de protocolo JSON al grid.
4. Obtener snapshot breve del grid visible, estilos, flags, cursor, selección, daño, modos y posición scroll. Liberar lock antes de layout/pintura. Agrupar texto por estilo compatible sin romper anchura de celdas.
5. GPUI pinta fondo, celdas/glyph runs, selección, decoración, cursor y overlays. Aprovechar caché/text shaping de GPUI; no añadir superficie WGPU propia en el MVP. Redibujar por cambios; coalescer invalidaciones; full redraw cuando resize/tema lo exija.
6. Teclado, IME y mouse respetan modos activos (application cursor, mouse reporting, bracketed paste, alternate screen). Enviar bytes al PTY real con orden garantizado. Resize del pane actualiza emulador y PTY, no solo el dibujo.
7. Ctrl+C se envía al PTY salvo acción explícita de copiar. Copy/paste, scroll, selección, búsqueda y jump-to-bottom. No textbox fijo que imite prompt del CLI.

Unicode: ancho de celda derivado de métricas reales; validar combinantes, CJK, emoji, box drawing, caracteres Powerline y fallback. Fuente Azeret Mono 14 unidades lógicas, ajuste/zoom, ligaduras apagadas. Fallback explícito de glyphs; no sustituir ancho de celda arbitrariamente. Probar DPI 100/125/150/200 %, resize, IME y alternate screen. Paleta ANSI independiente del tema UI. No afirmar compatibilidad total de VT: documentar secuencias/modos realmente soportados. `TERM`/terminfo coherente con funciones reales y entorno (WSL, SSH futuro).

Límites iniciales configurables: scrollback 10.000 líneas por sesión; límite de memoria adicional definido por medición; 20 sesiones como objetivo de prueba, no límite garantizado. Salida PTY no se descarta para acelerar; backpressure y parseo acotado por turno, notificaciones de frame sí pueden coalescerse. No acumular copias ilimitadas de stdout. OSC 52: bloquear escritura/lectura de clipboard implícita por defecto; OSC 8 y URLs: apertura explícita y esquema permitido; títulos y metadatos no confiables, sanitizar. No renderizar imágenes inline inicialmente; no ejecutar comandos por secuencias terminal.

## 6. Runtime, concurrencia, procesos y cierre

- GPUI thread: input, render, snapshots, tareas ligeras; sin I/O bloqueante, waits de procesos o SQLite.
- Tokio: adaptadores, scheduler, timers, tareas cancelables, canales acotados. No crear runtime por sesión. Si SDK ACP usa futuros !Send/LocalSet, aislar executor según API verificada; no forzar Send ni bloquear hilo gráfico.
- Alacritty workers: lectura/parseo PTY y escritura ordenada; verificar mecanismo real de event loop seleccionado.
- Storage worker: conexión de escritura única, transacciones, migraciones, respuestas asíncronas a app; errores explícitos.
- Separar eventos fiables de invalidaciones visuales coalescibles; no bloquear productor PTY indefinidamente esperando UI. Medir presión de colas.
- Supervisión: conservar handles reales de procesos y estado de salida, no solo PID susceptible de reutilización. Windows: evaluar Job Objects para control de hijos (probar interacción con ConPTY y nested jobs); Unix: proceso/grupo/sesión según PTY; no matar procesos ajenos ni garantizar control sobre hijos desacoplados.
- Interrupt es distinto de Stop y ForceKill. Stop intenta mecanismo soportado y espera timeout acotado fuera de UI; force kill requiere decisión explícita si hay trabajo activo. Drenar salida según capacidad, cerrar handles y workers. Limpiar en error de spawn parcial. Nunca ejecutar como administrador por defecto.
- Cerrar vista no mata proceso. Última vista: mantener sesión mientras app viva, detener o cancelar. Al cerrar app con tareas vivas: confirmar salida y terminación o cancelar; no prometer sesiones vivas tras cierre/crash. Al reiniciar, reconstruir tabs/layout y marcar sesiones no reconectables como interrupted/disconnected; nunca reenviar comandos automáticamente. Daemon futuro: proceso dueño de sesiones, socket Unix/named pipe con ACL, autenticación local, protocolo versionado, reconexión y lifecycle independiente.

## 7. Integraciones de agentes

| Modo | Uso | Estado disponible |
|---|---|---|
| PTY | CLI original de Codex, Claude Code, OpenCode, Gemini CLI o shell | proceso y actividad; tarea Unknown sin señal fiable |
| Structured Codex | Codex App Server por stdio | eventos, conversaciones, turnos y aprobaciones que exponga versión |
| Structured ACP | SDK Rust y agente/adaptador compatible | capacidades negociadas; prompts, eventos, permisos y operaciones según soporte |

Adapter API conceptual: `discover`, `capabilities`, `start`, `send_prompt`, `cancel`, `respond_approval`, `resume`, `shutdown`. Cada método opcional requiere capability; resultados Unsupported/Unavailable/PermissionDenied explícitos. Detección de ejecutable por PATH y override elegido, verificar versión con timeout, no instalar ni actualizar automáticamente. En Windows, soporte de launchers .cmd/.bat requiere ruta de lanzamiento controlada y pruebas de quoting; no tratar texto arbitrario como comando. Perfiles personalizados requieren revisión/confirmación. Nunca almacenar tokens externos ni importar credenciales sin permiso. Autenticación via mecanismos oficiales y flujos soportados del proveedor; no garantizar reutilización de suscripción ni saltar límites.

Codex App Server: proceso hijo dedicado, JSON-RPC bidireccional por stdio según documentación de versión; inicializar, gestionar IDs de request/response y notifications, thread/start o resume, turn/start e interrupt y solicitudes de aprobación entrantes según schema real. Leer stdout JSON con límites y framing, stderr separado, timeout/cancelación y teardown; validar generación de tipos/esquema por la versión instalada. Proveedor puede cambiar API y campos experimentales; no depender de ellos inicialmente. Mapear eventos a estado común conservando metadata necesaria. UI structured timeline/composer distinto de terminal original; no duplicar ejecución de la misma tarea.

ACP: SDK oficial Rust, stdio, negociación de versión/capacidades y sesión; adapters según registro oficial y plataforma. No confundir ACP (aplicación ↔ agente) con MCP (agente ↔ herramientas). Si el proveedor exige SDK/adapter/Node u otro runtime, mostrar requisito. Implementar handlers de fs/terminal solo si necesarios, bajo política de permisos; verificar paths, prevenir symlink escapes donde aplique, y no abrir acceso global por defecto. Protocolo de agente no constituye sandbox.

Aprobaciones: conservar request ID original y sesión/run; mostrar acción exacta, cwd, ruta/comando, alcance y opciones que realmente admite el proveedor. Decisión única correlacionada; timeout/disconnect no autoriza. Bloquear permisos persistentes por defecto; si el proveedor permite autoaprobación no activarla automáticamente. Métricas de tokens/cuotas solo por datos oficiales disponibles, N/A en resto. No inferir Thinking, Completed, WaitingForApproval a partir de colores/spinners de CLI. Notificaciones locales sin secretos por defecto.

## 8. Persistencia y configuración

G2-01 introduce `ryftcode-storage`, un worker compartido por los repositorios y confirmaciones asíncronas con backpressure. Los metadatos y el layout comparten transacción y el cliente debe presentar su revisión esperada. El workspace reconstruye el árbol remapeando los ID de persistencia a ID de ejecución, sin asociar procesos a las vistas recuperadas. El control de procesos permanece en G1 y el runtime estructurado se reserva para G3. [Contrato G2-01](g2-storage.md) · [ADR vigente](adr/0004-native-agent-workspace.md).

Datos locales mediante rutas de `directories` o equivalente nativo. Windows: preferencia local bajo `%LOCALAPPDATA%/RyftCode` (verificar API), macOS Application Support y Linux XDG. No depender de cwd. Una instancia dueña de escritura en MVP (lock/mecanismo de instancia con recuperación segura); SQLite foreign_keys ON, WAL en disco local si compatible, busy_timeout acotado, migraciones SQL transaccionales/versionadas. Validar backup/restauración con API SQLite, no copiar DB activa sin WAL. Config TOML versionada, defaults explícitos, parseo validado, escritura atómica donde el SO permita; conservar archivo anterior si inválido. Separar config de layout mutable. Logs rotados con límites; no capturar entorno completo o terminal por defecto.

| Tabla | Datos principales |
|---|---|
| projects | id, name, canonical_path, created_at, last_opened_at |
| sessions | id, project_id, mode, provider, title, cwd, profile_id, timestamps, last_known_process_status, archived_at |
| workspaces | id, name, layout_json, schema_version, updated_at |
| agent_profiles | id, provider, display_name, safe_config_json (sin secretos) |
| provider_sessions | session_id, provider, external_session_id, protocol_version |
| task_runs | id, session_id, status, started_at, ended_at, summary opcional (fase structured) |
| approval_records | id, run_id, decision, time, metadata mínima (fase structured) |
| worktrees | id, project_id, session/task_id, path, branch, base_commit (fase Git) |
| schema_migrations | versión y fecha |

Layout JSON validado (profundidad acotada, sin ciclos, ratios en rango, hojas referencian sesiones). Borrar historial no borra directorios ni worktrees. Proteger archivos con permisos del usuario; no prometer cifrado por defecto de SQLite. Keyring/almacén OS para secretos gestionados por RyftCode; no fallback plaintext si no está disponible. Transcripts opt-in, límites/retención, borrado explícito y advertencia de contenido sensible; redacción best effort, no perfecta. No enviar datos a servicios propios sin consentimiento. La comunicación de proveedores externos sigue sus términos.

## 9. Git y orquestación posterior

Git CLI con args explícitos, rutas canonizadas, ejecución en cwd validado, no concatenación shell. Repos no confiables pueden activar hooks/config y otros mecanismos de ejecución: mostrar confianza y solicitar acción para operaciones que ejecuten código. Worktree opt-in creado desde commit/ref explícito, con rama única y directorio de RyftCode, registrar antes/después y manejar fallos. No ejecutar reset --hard, clean -fd, force push, merge destructivo o eliminación de worktree sucio automáticamente. Git worktrees separan archivos de trabajo, no permisos; comparten repo, recursos y posibles secretos. No copiar `.env` automáticamente. Revisar diffs, pruebas y aprobación antes de integrar; no hacer push por defecto.

Orquestador futuro: DAG de tareas acíclico, dependencias tipadas, límites globales/por proyecto/proveedor, presupuesto cuando datos reales existan, cancelación, retry solo idempotente y explícito, estados Blocked/Ready/Running/NeedsReview/Failed/Cancelled/Done, política de errores y registro. Default de concurrencia automática conservador (p.ej. 2–3) ajustable; distinto de número de terminales abiertas. Agente Explorer read-only, roles de implementación con alcance y permisos de proveedor, revisión humana. No usar el mismo directorio para múltiples escritores por defecto; worktree por tarea de escritura cuando se habilite. No prometer sandbox basado en roles de texto. No mezclar automáticamente ramas ni ejecutar comandos por salida de otro agente.

## 10. Seguridad y threat model

- Amenazas: repositorios, prompts, scripts, salida ANSI/OSC y respuestas de agente no confiables; plugins/adapters maliciosos; exposición de credenciales; operaciones destructivas; procesos huérfanos; suministro de dependencias.
- Principio de mínimo privilegio: sin administrador/root; no heredar secretos innecesarios en workers estructurados; conservar compatibilidad de shells con entorno esperado y explicar alcance. No exponer servicios de red por defecto.
- Shell PTY tiene permisos del usuario: RyftCode no intercepta ni garantiza autorización de todos los comandos internos. El sandbox y permisos de proveedor son independientes. Si se necesita aislamiento fuerte, diseñar sandbox de SO/VM posterior y validar. Worktree no es sandbox.
- Repos no confiables: requerir confianza para agente automatizado; el shell interactivo puede ejecutar startup scripts; documentar. Paths canónicos, comprobar límites de carpeta y symlinks cuando se ofrece acceso mediado; no confundir verificación de path con aislamiento absoluto.
- Protocolos: validar tamaño de mensajes, framing, IDs, errores y timeout; no registrar payloads secretos; sanitizar texto de UI y bloquear acciones externas por salida no confiable. Clipboard/links con políticas explícitas.
- Aprobaciones conservadoras, sin autoaceptación; cierre de procesos seguro; secretos en almacén OS; datos locales y retención; exportación con confirmación.
- SCA/licencias: cargo deny/audit, revisar dependencias directas/transitivas y licencias de fuentes/iconos; distribuir notices y OFL de fuentes, SBOM en release. Firmar instaladores y verificar updates si se implementan; no auto-updater en MVP.

## 11. Prueba técnica bloqueante (v0.1 / spike)

En Windows x64 real con MSVC/Windows SDK, Rust via rustup, Git, toolchain documentado según GPUI. Linux CI no sustituye ejecución gráfica Windows. Probar en release y debug cuando corresponda:

1. Ventana GPUI con fuente Azeret Mono e Inter, foco y DPI; verificar aceleración y driver de GPU.
2. PTY PowerShell real (powershell.exe y pwsh si instalado), echo Unicode, ANSI truecolor, cursor y resize de grid.
3. Segundo PTY independiente, dos panes, comando largo en paralelo; UI responsiva; mover foco sin fuga de input.
4. TUI real (Codex o Claude si instalado/autenticado, y fixture local determinista sin red) con alternate screen, redraw, Ctrl+C, scroll, mouse y bracketed paste según soporte.
5. Resize 100/125/150/200 %; CJK/emoji/combining/box drawing; selección/copy/paste/IME; fallback; no clipping ni corrupción de grid.
6. Cerrar pane/tab/app; verificar child exit y recursos; test spawn inválido, alto volumen de salida, cola saturada y cancelación.
7. Medir consumo y latencia; auditar licencias y dependencia GPUI única; registrar commit, toolchain, logs y limitaciones. Si no pasa, corregir con alcance acotado; no migrar silenciosamente a Winit/WGPU ni sustituir terminal por mock.

Salida: ADR con GO/NO-GO, dependencias pinneadas, evidencia reproducible, comando de build y pruebas. No avanzar a UI completa si no hay terminal funcional nativa y render correcto en Windows. En caso de bloqueo, evaluar primero GPUI sin Kit, otra versión compatible, o candidato gpui_terminal; después alternativa Winit+WGPU con estimación de costo.

## 12. Estrategia de pruebas y presupuestos

Unit: estado de sesiones, árbol layout, config, mapper de eventos, política de permisos, DAG posterior. Property: resize, ratios y transiciones válidas, parseo por fragmentos. Integración: PTY fixture y child processes, SQLite migrations/restore, mock JSON-RPC/ACP con requests entrantes y cancelación, paths especiales Windows, Git repo temporal. E2E: app en Windows nativo con shells reales, screenshots y pruebas manuales donde framework no automatiza. CI: fmt, clippy, test, audit/deny, build release Windows; añadir macOS/Linux y no marcar soporte sin smoke nativo. No usar credenciales reales en CI; tests opt-in para agentes externos, nunca consumir cuenta sin permiso.

Metas iniciales, no resultados: RAM app en reposo 40–80 MB objetivo exploratorio; CPU idle <1% total del equipo con cursor blink configurado; arranque a ventana interactiva <1 s en SSD; 60 FPS durante interacción si display permite; p95 tecla→frame <50 ms local sin red; 20 PTY abiertas, estabilidad con 4 activas visibles. Objetivos revisables tras baseline. Medir por separado memoria privada/working set de app, GPU y procesos hijos, incluir hardware/OS/resolución/DPI/build/scrollback/número de panes; repetir y publicar mediana/p95. Carga sintética sostenida: no pérdida de bytes, UI responsive, memory bounded y cierre sin fugas observables. No prometer performance de proveedores ni tokens/segundo.

## 13. Entregas incrementales

- v0.1 Foundation: spike, core/terminal/UI/platform, ventana, tema, shell PTY real, tabs/splits, resize/inputs, cierre seguro.
- v0.2 Native Agent Workspace: Home, proyectos, restauración local, detección y lanzamiento CLI por PTY, Activity Bar, filtros, archivo y paleta. Estado de tarea Unknown en PTY.
- v0.3 Agent Conversations & Review: ACP, Codex App Server, aprobaciones estructuradas, composer y Markdown nativos, Git y revisión de diffs. Integraciones detrás de capacidades.
- v0.4 Orchestrator: DAG, roles, límites, coordinación y revisión humana.
- v1.0 Production: estabilidad, pruebas multiplataforma, instaladores firmados si certificados disponibles, docs, licencias y benchmarks.

Siguiente fase: prompt maestro `AGENTS.md`/documento de ejecución, luego backlog con IDs, dependencias, criterios de aceptación y gates. No implementar todo en una sola solicitud. Subagentes de exploración, UI, terminal, seguridad/tests pueden trabajar en paralelo después de cerrar interfaces; integrador único y worktrees separados cuando sea apropiado.

## 14. Referencias primarias consultadas

- GPUI (README upstream): https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md
- GPUI Kit: https://github.com/longbridge/gpui-kit
- Zed terminal view (referencia de arquitectura; revisar licencias antes de reutilizar): https://github.com/zed-industries/zed/blob/main/crates/terminal_view/README.md
- Alacritty crate: https://docs.rs/alacritty_terminal/latest/alacritty_terminal/
- Alacritty Windows ConPTY: https://github.com/alacritty/alacritty/blob/master/alacritty_terminal/src/tty/windows/conpty.rs
- Candidato gpui_terminal: https://docs.rs/gpui-terminal/latest/gpui_terminal/
- Codex App Server: https://learn.chatgpt.com/docs/app-server y https://github.com/openai/codex/blob/main/codex-rs/app-server/README.md
- ACP SDK: https://github.com/agentclientprotocol/rust-sdk ; registry: https://github.com/agentclientprotocol/registry
- rusqlite: https://github.com/rusqlite/rusqlite

Pendientes: prototipo real en Windows, fijar dependencias, compatibilidad de fuentes, benchmark, auditoría de licencias completa, validación comercial de marca y activos gráficos finales. Ninguna de esas pruebas se ha ejecutado en esta etapa.


## Contratos internos de G3

G3 Intelligence añade contratos pasivos en `ryftcode-core::intelligence`. El scope usa ID local de proyecto, identidad de sesión y revisión de política con expiración monotónica. El permiso solicitado queda ligado a una operación específica. G3 carece de emisor y ejecutor de grants. El manifiesto de Context sirve de preview y el verificador de Evals solo correlaciona evidencia sintética. [ADR 0007](adr/0007-independent-intelligence.md) · [Especificación Intelligence](RYFTCODE-INTELLIGENCE-MASTER-SPEC.md).

Memory usa UUID persistentes de proyecto y el escritor SQLite existente. Su migración v3 añade registros y revisiones. La escritura es explícita, con alcance exacto y CAS, y la búsqueda se limita al ámbito elegido. Settings compone la pantalla sobre el repositorio asíncrono. Los prompts, conversaciones y metadatos de agentes conservan su flujo anterior. [Implementación y límites](reports/G3-INTELLIGENCE-FOUNDATION.md).

La vista ACP mantiene mensajes virtualizados en GPUI. Un renderer de Markdown local interpreta un subconjunto acotado y muestra destinos de enlaces como texto. El drenaje de stderr usa un canal físico independiente de JSON-RPC, descarta contenido y admite contadores locales optativos. [Integración ACP](reports/G3-03-OPENCODE-ACP.md).

El ADR 0005 autoriza el desarrollo condicionado. El árbol compartido admite terminal, conversación y referencias de documento. `PaneId` y `TabId` identifican vistas. La terminal, sesión de agente, conversación, proyecto y documento tienen identidades independientes. Los presets y visores de G3 se desarrollan según las subtareas del roadmap. [ADR](adr/0005-g3-conditioned-transition.md) · [Contratos](reports/G3-01-AGENT-ADAPTER.md).

El formato de layout 2 conserva la lectura de snapshots de terminal G2 de versión 1 y valida profundidad, proporciones e identidad de paneles. Restaura la referencia de conversación como una vista desconectada. Los mensajes se mantienen en memoria durante la sesión. OpenCode conserva su historial conforme a su configuración. GPUI consume eventos acotados y las operaciones stdio se realizan en workers. [Integración ACP](reports/G3-03-OPENCODE-ACP.md).
