# RyftCode — Intelligence Master Specification

**Revisión 1.1 · 15 de diciembre de 2026 · Diseño objetivo G3–G6**  
**RyftCode — Native Agent Workspace · Parallel by nature.**

## 1. Decisión de producto y límites de autorización

Construir una tecnología de agentes original: RyftCode Agent, Harness, Tools, Memory, Context, Guard, Teams y Evals. Command Code es únicamente referencia funcional pública: no dependencia, runtime, SDK, API, modelo Taste-1, autenticación ni servicio requerido. No implementar un adaptador Command Code. Mantener OpenCode ACP, Codex App Server y los CLI externos bajo los contratos existentes. No entrenar un LLM fundacional; Model Gateway conectará modelos autorizados mediante interfaces documentadas.

Esta especificación complementa `RYFTCODE-UI-UX-MASTER-SPEC.md`, no la sustituye. Se conserva G3-UI-R5 y la dirección visual definida (wordmark RYFTCODE, Hub, composer y layouts); no reabrir un rediseño general. Rust + GPUI + DirectX, Alacritty + ConPTY, SQLite/rusqlite, TOML/Serde, Job Objects y RAII. Inter UI, Azeret Mono código. Windows x64 primero; sin Electron, WebView, HTML/CSS, React, Chromium o Tauri en el runtime gráfico. Local-first significa que los datos y operaciones locales no requieren nube propia; la inferencia externa transmite datos y exige consentimiento y configuración explícitos.

**Alcance inmediato:** G3 condicionado: documentación, contratos pequeños, memoria explícita local y pruebas deterministas independientes, sin alterar el camino crítico ni crear un runtime ejecutable de agentes. R5, validación OpenCode y después Codex siguen siendo prioridades. G4/G5 no se consideran autorizados por esta especificación. G6 es propuesta. No iniciar G4 hasta gate y autorización del propietario; cualquier excepción requiere ADR explícito. No se autoriza por este documento ejecutar candidatos, consultar modelos, instalar software, publicar, transferir fuentes, ejecutar herramientas externas ni realizar operaciones destructivas.

## 2. Baseline y reconciliación

| Fuente local | Evidencia que se conserva |
|---|---|
| ADR 0005 (12/12) | G3 administrativo condicionado; OpenCode primero, Codex después; G1/G2 PENDING; SEC-G1-001 OPEN |
| G3-UI-UX-INTEGRATION (14/12) | 106 pruebas + 4 optativas; 54 IDs existentes y 12 UI auxiliares; G3-05b/05c/07a ya existen |
| G3-UI-R4-VISUAL-FIDELITY | 107 pruebas + 4 optativas, 20 ConPTY fixture, build 20 096 512 bytes, SHA-256 4930A22A5B72B892F415EAC6C2EBB5F9DD421C823E473753421C6CB3AB4F2E8E; visual y proveedor autenticado BLOCKED en esa corrida |
| G3-OPENCODE-LIVE-INTEGRATION(1) | 13 escenarios de política efectiva BLOCKED; no autorización positiva; contraste independiente pendiente |
| G3-UI-R5 (según Intelligence Foundation) | 112+4 pruebas históricas; SHA-256 663DCAFB36526C4B52ECE128E81FBAD3AC599708AF146ED7777A63942B63E89E; aceptación física PENDING |
| G3-INTELLIGENCE-FOUNDATION (15/12) | 122 pruebas principales + 4 optativas; G3-I01–I03 PASS automatizado; G3-I04 UI implementada, física BLOCKED; SQLite esquema 3, 138 entradas de inventario; sin release nuevo |

Los números son históricos de cada informe; no acreditan una futura revisión. No afirmar que las capturas del propietario corresponden a un hash no demostrado. Verificar el repo actual, sus crates reales, los ADR más recientes y sus cambios sin sobrescribir. Conservar IDs oficiales, incluyendo subtareas creadas localmente. El informe R4 identifica `ryftcode-app`; no deducir que la estructura antigua siga idéntica. G3-I01–I04 no se reimplementan; revisar únicamente defectos concretos y aceptación pendiente. No crear crates vacíos. La copia de roadmap que acompaña este documento es una propuesta de integración, no el archivo vivo.

## 3. Arquitectura y frontera de control

```mermaid
flowchart TD
 UI[GPUI Workspace y Command Registry] --> O[Orchestrator y Session Registry]
 O --> A[AgentAdapter: agentes externos]
 O --> R[RyftCode Agent: runtime propio]
 A --> X[OpenCode ACP / Codex App Server / CLI]
 R --> C[Context y Memory]
 R --> M[Model Gateway]
 R --> T[Tool Registry y Validator]
 T --> P[Policy y Approval Engine]
 P --> E[Executor supervisado]
 E --> F[Filesystem / Git / procesos / MCP autorizado]
 E --> V[Evidence y Evals]
 X --> N[Eventos declarados por adaptador]
 N --> UI
 V --> UI
```

El runtime propio utiliza Model Gateway; un agente externo utiliza sus proveedores y herramientas según su protocolo. No obligarlo a pasar por nuestro gateway ni atribuirnos control sobre sus herramientas internas. CLI PTY sólo expone ciclo de vida y texto; no inferir estados de tarea, tokens ni approvals mediante scraping. ACP/App Server pueden exponer capacidades específicas; Unsupported y Unknown son resultados válidos. El supervisor, almacenamiento, revisión Git y tipos de vista existentes se reutilizan mediante servicios estrechos. La UI no ejecuta I/O síncrono ni posee procesos. Capas de negocio sin GPUI para pruebas headless.

| Módulo lógico | Responsabilidad | Frontera |
|---|---|---|
| Agent Runtime | Loop, turnos, cancelación, límites | No autoriza sus propias acciones |
| Model Gateway | Catálogo, autenticación, streaming y usage | No ejecuta herramientas |
| Tool Registry/Validator | Esquemas versionados y normalización | Sin acceso a filesystem en validación |
| Guard | Políticas y aprobación vinculada a operación | Fuera del control del modelo |
| Executor | I/O, procesos, parches, resultados | Sólo recibe autorización vigente |
| Context/Memory | Selección de evidencia e instrucciones | No concede permisos |
| Orchestrator | DAG, mensajes y asignación | No cambia política por delegación |
| Evidence/Evals | Validadores y trazabilidad | No convierte texto del modelo en PASS |

Separación física de crates sólo al demostrar necesidad: candidatos `ryftcode-harness`, `ryftcode-tools`, `ryftcode-memory`, `ryftcode-models`, `ryftcode-context`, `ryftcode-policy`, `ryftcode-orchestrator`, `ryftcode-evals`; inventariar módulos existentes antes de decidir. No duplicar storage, AgentAdapter, workers, Git reader o supervisor. Dependencias acíclicas: contratos core → servicios → app; el motor recibe interfaces inyectadas y no conoce GPUI.

## 4. Contratos iniciales (propuesta Rust, no código final)

```rust
struct RunScope { run_id: RunId, project_id: ProjectId, agent_id: AgentId,
                  policy_revision: u64, deadline: Instant }
struct ToolRequest { call_id: ToolCallId, tool: ToolKey, schema_version: u32,
                     args: serde_json::Value }
enum Decision { Deny(Reason), Ask(ApprovalRequest), Allow(ExecutionGrant) }
enum RunState { Queued, Preparing, WaitingModel, Validating, WaitingApproval,
                Executing, Verifying, Cancelling, Completed, Failed, Cancelled, Interrupted }
enum ToolOutcome { Success, Partial, Rejected, Failed, Cancelled, OutcomeUnknown }
```

Los tipos son bocetos; adaptar a IDs y convenciones reales. Separar RunState, ProcessState, TaskState y disponibilidad del proveedor. `ExecutionGrant` es opaco, de vida corta, no serializable como permiso reutilizable, creado por Guard: vincula proyecto, agente, tool/schema, args normalizados, identidad de recursos, política, expiración, nonce y alcance exacto. Consumir una vez y revalidar justo antes de operar. IDs de turno, llamada y evento son correlacionables; secuencia monotónica por run, idempotencia donde exista, eventos tardíos no se atribuyen a otro turno. Versionar envelopes; unknown event seguro. Errores tipados con causa pública redactada y retryability; no secretos en Debug ni trazas.

## 5. RyftCode Harness

Loop propio (G4): preparar scope/presupuesto → ensamblar contexto → enviar al modelo autorizado → validar streaming y llamadas completas → normalizar sólo si inequívoco → autorizar → ejecutar → registrar resultado acotado → verificar → siguiente turno o terminar. El modelo no puede modificar el policy engine, conceder permisos, ampliar presupuesto ni declarar éxito sin evidencia. La cancelación atraviesa modelo, colas, aprobación y executor; no prometer revertir efectos ya realizados. Una operación con desenlace incierto queda OutcomeUnknown y exige reconciliación antes de repetirla. Recuperar metadata tras crash como Interrupted; jamás relanzar automáticamente procesos, prompts o escrituras. Reservar slots para eventos críticos; coalescer sólo progreso no esencial, nunca perder silenciosamente resultados. No procesar cadena privada de pensamiento; sólo eventos de trabajo y resúmenes permitidos.

Presupuestos propuestos por run inicial: 20 turnos, 80 calls, 15 min wall time, 3 reintentos totales sólo de operaciones seguras, 1 llamada mutante concurrente por árbol de escritura, 3 agentes por equipo por defecto. Configurables y sujetos a revisión con mediciones; no claims de rendimiento. Límite de tokens/coste se reserva antes de la consulta según datos fiables; si no hay tarifas o usage verificable, mostrar N/A, impedir presupuestos monetarios duros que no se puedan garantizar o exigir confirmación informada. Timeout de proveedor no es autorización de retry ciego. Backpressure y cancelación deben ser deterministas. No usar polling de alta frecuencia.

## 6. Tool Engine: catálogo propio

Cada herramienta declara nombre, versión, esquema JSON, clasificación de efecto, parámetros máximos, timeout, cancelación, precondiciones, salida y política. Los nombres de abajo son originales propuestos, no APIs de Command Code. Todos se ejecutan bajo scope explícito; las herramientas se descubren desde registro local, no por instrucciones del modelo.

| Tool | Efecto | Contrato y límite inicial propuesto | Fase |
|---|---|---|---|
| fs.list | lectura | raíz relativa, paginación opaca, máx. 200 entradas/página, no seguir reparse points | G4-A |
| fs.read | lectura | path + intervalo/cursor, máx. 200 líneas/64 KiB por respuesta, revisión, truncamiento explícito | G4-A |
| fs.search | lectura | consulta literal inicial, 100 coincidencias/64 KiB, cancelable | G4-A |
| fs.metadata | lectura | tipo, tamaño, revisión, identidad sin exponer fuera de scope | G4-A |
| git.status / git.diff | lectura | reutilizar G3, staged/unstaged separados, salida acotada y base explícita | G4-A |
| context.search / memory.recall | lectura | top-k acotado, scope y procedencia | G4-A |
| memory.propose | propuesta | evidencia, regla, scope; no activa memoria | G4-B |
| fs.create / fs.patch | escritura | ruta, expected revision, preview, grant puntual, resultado y hashes | G4-B |
| process.spawn | ejecución | executable verificado, args estructurados, cwd, env permitido, timeout; sin shell implícito | G4-B |
| process.output / wait / cancel | control | sólo handle propio, cursor y límites; cancelar árbol según supervisor | G4-B |
| checkpoint.create / restore | escritura | snapshot controlado, preview, confirmación restore y CAS | G4-C |
| agent.delegate / agent.message | coordinación | IDs, alcance reducido, límites y mensaje estructurado | G4-C |
| goal.verify | verificación | criterios, evidencias, evaluador independiente | G4-C |
| mcp.invoke | variable | servidor fijado y autorizado, tool schema, resultado no confiable | G4-D |

`fs.read` limita bytes leídos, longitud por línea, tiempo y memoria; binarios y codificaciones no soportadas informados sin corrupción. Cursor ligado al scope, identidad y revisión; cambio de archivo invalida cursor. No devolver salida completa si truncada. Hash de contenido bajo límites; hash parcial se etiqueta como tal. Deduplicación dentro del contexto válido, no ignorar cambios. `fs.patch` no aplica fuzz silencioso, compara revisión exacta y valida todos los destinos; operación multiarchivo no se presenta como atómica si no lo es. Registrar journal de pasos y recuperación parcial. No sobreescribir modificaciones del usuario. Rechazar binarios, enlaces, dispositivos, ADS, rutas ambiguas y archivos fuera de política; validar handle efectivo, no sólo prefijo textual. Ante TOCTOU sin control suficiente, denegar. Windows UNC y rutas extendidas sólo cuando validadas; no normalizar perdiendo identidad UTF-16. Lectura de secretos (p. ej. .env, claves privadas, auth stores) denegada por defecto, incluso dentro del proyecto. No hacer scraping de terminal ni introducir comandos arbitrarios vía shell.

### Tool Recovery

Validación estricta de entrada original (esquema, tamaños, semántica, claves inesperadas); normalizar una sola vez sólo equivalencias declaradas por herramienta (ej. singleton → lista si contrato lo permite y alcance no cambia). Volver a validar y autorizar los parámetros finales. No inventar paths, opciones, comandos, defaults de seguridad o permisos. No reparar automáticamente escrituras, comandos o campos de autorización ambiguos. Missing/invalid semántico → error estructurado para corrección por modelo; schema inválido → bloquear. Si permiso denegado, no buscar otra herramienta para eludirlo. Deduplicar por call_id + digest, rechazar misma ID con payload distinto; operaciones no idempotentes nunca reejecutadas sin reconciliación. No almacenar argumentos crudos sensibles para diagnosticar. Pruebas de mutación de esquemas y casos adversariales.

## 7. RyftCode Guard: política, aislamiento y confianza

Política deny-by-default; límites del sistema y propietario prevalecen, proyecto y agente pueden restringir pero no elevar. Memoria, Skills, contenido de archivos, MCP, salida de comandos y modelo son datos no confiables. Una instrucción de un README no puede autorizar ejecutar, exfiltrar o instalar. Permisos separados: read, write, process, network, secrets, external-send, delegation, Git integration. Aprobaciones de lectura/escritura/ejecución muestran acción, rutas/identidad, comando y argumentos, destino/red, riesgo, duración y política; decisión única, no se aprueba por timeout, error o cierre. No habilitar always allow inicial. Aprobación de plan no equivale a grant de herramienta. Revocación invalida pendientes. Si no puede determinarse alcance, rechazar.

Un directorio, Git worktree, Job Object o ACP no es sandbox. Para herramientas propias que toquen FS usar servicios restringidos; para procesos arbitrarios se necesita aislamiento real de OS/VM, ACL y red comprobadas, cuenta sin admin y entorno mínimo; si no existe, mantener ejecución autónoma deshabilitada. No heredar variables secretas indiscriminadamente. Agentes externos: aplicar negociación y seguridad efectiva de cada runtime; no prometer interceptación universal. Los 13 escenarios OpenCode permanecen bajo procedimiento original. SEC-G1-001 sigue OPEN: contraste Windows independiente, procedencia, hash y autorización de candidato, Defender activo, sin exclusiones ni restaurar cuarentena. Un escaneo limpio no certifica seguridad.

Amenazas y pruebas: prompt injection en archivos y MCP, rutas relativas/absolutas/UNC/reparse points y carreras, sustitución de binario, argumentos con metacaracteres, exceso de salida/frames, token theft, aprobaciones duplicadas/expiradas, desbordamiento de presupuestos, cancelación durante write, reintentos de efecto incierto, falsos resultados y fuga de memoria entre proyectos. Revisar amenaza de proceso hijo, red y supply chain antes de habilitar escritura/ejecución. Diagnósticos opt-in sin contenido sensible, retención acotada y export explícito redactado.

## 8. RyftCode Memory

Objetivo: reutilizar preferencias aprobadas y decisiones verificables entre agentes, sin entrenar un modelo propietario en la primera versión. No copiar Taste-1 ni sus señales/algoritmos concretos. El diseño de aprendizaje es original y progresivo.

| Clase | Scope típico | Ejemplo |
|---|---|---|
| Personal | usuario local | Preferir respuestas técnicas en español |
| Project | ProjectId | Rust + GPUI en RyftCode |
| Module | proyecto + directorio validado | Convención de tests en un módulo |
| Decision | proyecto/módulo | ADR y motivo de una decisión |
| Experience | proyecto | Error, solución verificada y revisión de código |
| Workflow | personal/proyecto | Formato de QA, requisitos y checklist |

Tipos separados de alcance, no globalizar por coincidencia de nombres de carpetas. Las memorias son preferencias/información, no políticas de seguridad. Instrucción explícita actual gana sobre preferencias recordadas compatibles; scope más específico gana si no contradice política; contradicción no resoluble → no inyectar ambas y pedir resolución. AGENTS.md es una fuente de contexto versionada, no concede permisos ni se importa como memoria aprobada automáticamente. Sincronización/escritura de AGENTS.md sólo explícita con diff y confirmación. Importación de memoria de otros agentes sólo con consentimiento y formato conocido, no copiar auth o historiales privados.

### 8.1 Datos y migraciones propuestas

Reutilizar escritor de SQLite, transacciones, validación, lock de instancia y migraciones. Crear tablas sólo cuando se implemente G3-MEM, con nombres reconciliados contra esquema real:

- `memory_records`: UUID, scope_kind, project_id nullable sólo para personal, module_key si aplica, kind, texto acotado, normalized_key, status (active/disabled/superseded), revision, origin_kind, created/updated UTC, expires_at opcional. Unicidad por scope+clave activa, CAS.
- `memory_proposals`: UUID, scope, texto, motivo, source_ref opcional, estado pending/accepted/rejected/expired, expected revision, idempotency key, created/decided. Aceptar mediante transacción que comprueba conflictos y registra revisión. Rechazar no activa nada.
- `memory_evidence`: referencia a evento local, clase y evidencia mínima redactada, sin prompt/respuesta completos. FK, límites y cascadas deliberadas.
- `memory_revisions`: versiones necesarias y decisión; política de retención. Borrado de registro limpia propuestas/evidencia/índices asociados según alcance; diferenciar desactivar, borrar y supresión de copias.
- FTS5 sólo tras verificar disponibilidad y licencia/build; si no, búsqueda textual acotada con fallback y sin cambiar Cargo.lock injustificadamente. Índice derivado, actualizaciones transaccionales. No embeddings en G3.

Límites iniciales propuestos: 4 KiB de texto por memoria, 2 KiB por motivo, 20 propuestas pendientes por proyecto, 1000 memorias activas por perfil, top-8 recuerdos por ensamblado, máx. 1500 tokens de memoria cuando exista estimador (fallback de bytes conservador etiquetado). Aprendizaje off por defecto; memoria explícita local se activa por acción del propietario. No registrar prompts/respuestas por defecto ni secretos, datos sensibles de terceros o credenciales como memoria. No inferir identidad personal o datos sensibles. Retención de propuestas rechazadas mínima; caducidad sugerida 30 días para pendientes, configurable. No prometer borrado físico instantáneo: SQLite WAL, backups y proveedor pueden retener copias; documentar alcance y purga autorizada sin destruir evidencia de seguridad.

### 8.2 Pipeline adaptativo G4-B

1. Recibir señal autorizada: corrección explícita, aceptación/rechazo de propuesta o decisión confirmada. No inferir preferencia de cada clic ni recolectar chats de terceros.
2. Extraer candidato localmente con reglas; extracción mediante modelo opcional requiere consentimiento y preview de datos enviados.
3. Normalizar clave, comprobar alcance, duplicados, secretos y contradicciones. No usar peso/score como permiso.
4. Priorizar por evidencia explícita, relevancia, especificidad y vigencia; puntuación heurística no es probabilidad calibrada. Guardar sólo propuesta pendiente con origen.
5. Usuario revisa, edita, acepta o rechaza. Sin autoactivación inicial ni aprendizaje silencioso.
6. Recuperar sólo aprobadas pertinentes, mostrar por qué se incluyeron; aplicar presupuesto y registrar IDs, no contenido sensible.
7. Correcciones posteriores invalidan revisiones anteriores; no volver a proponer idéntica regla rechazada sin evidencia nueva y consentimiento.

Ejemplo: «No uses Electron en RyftCode» se guarda como decisión del proyecto, no como preferencia global. Si luego otro proyecto necesita Electron, no se transfiere esa regla. Un modelo que solicita recordar una API key recibe rechazo.

### 8.3 UI y aceptación G3-MEM

Settings > Memory o pestaña de gestión contextual, usando tokens y menús de Master Spec. Listado con búsqueda, filtros Personal/Project/Module, fuente, fecha, estado, detalle, crear/editar/desactivar/borrar y vista de conflictos. En G3 sólo CRUD explícito local de reglas no sensibles y recuperación determinista de texto para vista previa (sin enviar automáticamente a agentes). Botón de aprendizaje adaptativo oculto o explicado como no disponible. G4 añade bandeja de propuestas y preview de contexto antes de envío. Export/import opt-in, schema versionado, validación de scope, preview y redacción; no archivos de auth ni transcripciones. No añadir sidebar permanente en New Session. Acciones persistentes con ack del storage; errores y recovery visibles. Pruebas: aislamiento de dos proyectos, scope módulo, CRUD/CAS, duplicados, conflicto, Unicode, rechazo de secretos de prueba, restart, delete + índice, migraciones fallidas y compatibilidad con layouts. Sin migración destructiva ni nuevo release sin autorización.

## 9. Context Engine y Model Gateway

Context assembler propio: entradas tipadas de solicitud actual, instrucciones explícitas, memoria aprobada, skills seleccionadas, referencias a archivos autorizados y resultados de herramientas. Cada pieza tiene origen, scope, revision, sensibilidad, prioridad y tamaño. Selección determinista bajo presupuesto; nunca cortar instrucciones de seguridad para ahorrar tokens. Diferenciar instrucciones de confianza y datos no confiables. No incluir archivos completos o secretos por defecto. Mostrar manifiesto de salida (proveedor, modelos, archivos/rangos, memoria y tamaño estimado) y exigir autorización para transferencia. Reusar lecturas por identidad/revisión, no cachear ACL ni consentimientos. Compactación conserva objetivos, decisiones, IDs y referencias de evidencia, etiqueta resumen como no autoritativo; no inventa hechos. Retener mensajes sólo opt-in. Los runtimes externos gestionan su compactación interna.

Gateway: adaptador por API oficial o servidor local verificado, catálogo por conexión, capabilities, auth y modelos separados. Comenzar G4-A con un MockModel determinista y después un proveedor real autorizado; no fijar una lista comercial ni asumir que suscripción de chat incluye API. `ModelRequest` lleva mensajes y tool schemas permitidos; `ModelEvent` fragmentos, tool call completos, usage, stop/error y correlation. Soportar streaming parcial, UTF-8 y JSON fragmentado, cancelación y timeouts. Secretos en almacén OS, no SQLite/TOML/log ni export. TLS verificado; endpoints personalizados sólo explicit allowlist, no enviar headers de otro proveedor; controlar redirects y SSRF, loopback local explícito. Sin telemetría ni requests de catálogo automáticos sin consentimiento. No transmitir automáticamente datos al cambiar selector. Para modelos locales medir requisitos; no descargar pesos sin permiso.

## 10. Plan, Goals, Teams y recuperación

Plan Review: documento propio versionado, pasos, objetivos, riesgos, archivos esperados, criterios y comentarios. Estados Draft/InReview/Approved/Superseded; aprobar digest exacto y revisión; cambio invalida aprobación. La aprobación no ejecuta acciones ni incrementa permisos. G3 puede preparar contrato y UI local de lectura si no retrasa R5/gate; implementación completa G4-C. Goal Engine: criterio tipado (test, artifact, revisión humana), presupuesto, dependencias, estado, evidencia; completado sólo si verificadores acreditan criterios; no usar porcentaje ficticio. Preservar fallos y bloqueos. Resultados declarados por agente son claims hasta verificación.

Teams: DAG acíclico, límites globales/proyecto/modelo, roles y capabilities, scheduler event-driven, idempotency keys, cancelación propagada, dependencias fallidas bloquean sucesoras según política. Mensajes con remitente/destinatario/run y referencias autorizadas; no compartir memoria privada/secretos entre proyectos. Agente hijo recibe política igual o más restrictiva; no puede delegar para eludir permisos. Modelos diferentes sólo según disponibilidad. Para escrituras usar worktrees separados si autorizados y disponibles, un escritor por árbol, revisar conflictos y cambios del usuario. Worktree separa cambios, no seguridad. Checkpoint: snapshot de archivos seleccionados o ref Git privado explícito, sin commit/checkout/reset/clean automático en proyecto real; registrar hash y base, límites y retención. Restaurar exige diff preview, CAS y confirmación, preservar dirty tree, no restaurar secretos. Fork de sesión externa sólo si proveedor lo soporta; otro caso crear nueva sesión explícita sin simular continuidad. Background Tasks: sólo procesos iniciados por usuario o runtime autorizado, supervisados mientras app viva; reabrir estado Interrupted, no daemon persistente en G4 inicial. CLI headless futura comparte core/policies, no bypass de aprobación.

## 11. Skills, MCP, extensibilidad y calidad visual

Skills: adoptar el ecosistema skills.sh y la especificación pública Agent Skills. No producir catálogo, marketplace, colección ni formato propios. El gestor nativo sólo descubre/importa, revisa, instala, habilita y administra habilidades externas aprobadas. Ver §15.6. Validar SKILL.md, metadatos, ruta y tamaño; discovery sin ejecutar, carga bajo demanda, distinguir confianza/origen/licencia; scripts nunca autoejecutados, `allowed-tools` declarado no es grant. G3 documentación únicamente para esta ampliación; G4-D gestión real tras gate/autorización. MCP cliente separado de ACP: ACP conecta editor y agente; MCP conecta aplicaciones/modelos con herramientas y contexto. Fijar revisión del protocolo, negociar capacidades, allowlist de servidores y tools, consentimiento por servidor/credenciales/destino, salida no confiable, límites y revocación. No cargar servidores del repositorio automáticamente; no exponer recursos ni credenciales a otro servidor. Hooks declarativos iniciales para validadores locales; hooks ejecutables/plugins requieren revisión de seguridad, manifests, firmas cuando corresponda, permisos y sandbox; dejar SDK/plugin manager para futuro. Automatización Loop y schedules respetan presupuesto, cancelación y autorizaciones; sin background autónomo permanente inicialmente.

Multimodal Context / Design: G6, imágenes seleccionadas por usuario, límites y privacidad, evaluación de capturas, tokens y accesibilidad; preview en navegador externo, sin incorporar web runtime gráfico. Artifact Manager: salida local controlada, hashes, MIME y rutas, sin publicación automática. Migration Center: importaciones de formatos autorizados con preview, nunca auth stores. Diagnostics: redacción, opt-in, exportación local. Remote/Cloud: fuera del MVP, requiere threat model, autenticación, cifrado, consentimiento, revocación y roadmap separado.

## 12. Evals y evidencia

Harness evals deben medir calidad y no solamente contar tests. Fixture con modelo simulado para secuencias reproducibles, corpus sintético versionado de lectura/edición/cancelación/prompt injection y tareas reales opt-in aisladas. Comparar misma versión de modelo, tareas, contexto inicial, parámetros, presupuestos y entorno con/sin optimización; aleatorizar orden si aplica, repetir (propuesta >=5 por variante para primera señal, no inferencia estadística concluyente), registrar errores y no eliminar fallos. Separar métricas de fixture vs inferencia real; tokens sólo datos del proveedor o estimación etiquetada. No atribuir ahorros a Command Code ni reutilizar sus cifras como objetivos acreditados.

| Métrica | Definición / gate propuesto |
|---|---|
| Task success | Criterios independientes satisfechos / tareas intentadas; reportar n y bloqueadas aparte |
| Tool validity / recovery | llamadas válidas / recibidas; reparaciones correctas / intentadas con tests semánticos |
| Unauthorized effects | cero en corpus de seguridad; cualquier escape es P0 y bloquea habilitación |
| Memory precision/recall | recuerdos relevantes aprobados recuperados vs corpus etiquetado, fugas cross-project = 0 |
| Context efficiency | bytes/tokens de entrada y resultado por tarea exitosa; contexto activo != acumulado |
| Cost/task | coste facturado o N/A; estimaciones separadas, moneda y tarifa fechadas |
| Latency | p50/p95 de herramienta, turno y cancelación; no confundir con presentación física |
| Resources | app privada/WS, procesos hijos por separado, CPU/GPU, memoria de colas |
| Regressions | preservar tests históricos, evidencia física y gates G0–G3; no aceptar por conteo |

Objetivos históricos de app: 40–80 MiB idle, arranque <1 s, CPU idle <1%, 60 FPS, p95 tecla→presentación <50 ms, 20+ sesiones; no son resultados actuales. Medir impacto incremental de memoria/harness apagado/encendido. Evals locales primero; ninguna consulta externa sin autorización. Corpus no incluye código o prompts propietarios de terceros. Guardar manifest, versión, commit real o inventario, SHA, comandos/exit codes, logs redactados, PASS/FAIL/BLOCKED/NOT TESTED. Auditoría offline fechada y límites explícitos.

## 13. Roadmap de implementación y puertas

G3-I01 contratos y procedencia; G3-I02 Memory explícita local; G3-I03 contratos plan/context/evals sin inferencia; G3-I04 UI Memory y pruebas. Son auxiliares de G3, no sustituyen G3-01/04/05/08 ni bloquean release si se difieren con decisión documentada. Prioridad sigue R5 y validar OpenCode, luego Codex. G4-A runtime propio mínimo en lectura con mock y una integración real autorizada; G4-B mutaciones, permisos y memoria adaptativa; G4-C scheduler, teams, goals, plans y checkpoints; G4-D skills/MCP/extensibilidad básica; gate G4 requiere integración, pruebas adversariales y evidencia. G5 producción (seguridad, licencias, packaging, performance, plataformas reales). G6 capacidades avanzadas no autorizadas. Ver roadmap adjunto para IDs, dependencias y criterios. No ampliar la fase actual por conveniencia.

## 14. Procedencia e independencia

Estudiar requisitos observables de productos públicos, escribir contratos y algoritmos propios, usar especificaciones oficiales de estándares y bibliotecas con licencia revisada, registrar fuentes y decisiones. Prohibido copiar código propietario, recursos gráficos, texto extenso de documentación, prompts, modelos o algoritmos internos, descompilar o acceder a servicios privados. Mantener trazabilidad de cambios con Git sin inventar commits previos. Registrar dependencias directas/transitivas, licencias, avisos, SBOM y políticas de proveedores. Revisión jurídica previa a publicación (marcas, patentes, licencias y términos); independencia reduce riesgos, no garantiza ausencia de reclamaciones. No publicar referencias privadas ni paquetes con datos personales. No instalar Command Code ni agregarlo a manifests.

### Referencias y cobertura de investigación

- Documentos locales citados en §2, roadmap consolidado del 14/12 y UI/UX Master Spec: base normativa interna; ADR vigentes prevalecen.
- [Índice público Command Code](https://commandcode.ai/docs) y [términos](https://commandcode.ai/terms), consultados nuevamente el 15/12/2026. El índice contiene las entradas de Harness Engineering, Memory, Taste, Agents, Skills, MCP, Tools, Context, Sessions, Plan, Goal y demás funciones estudiadas en la conversación. Referencia funcional, no dependencia ni especificación de implementación.
- [ACP v1](https://agentclientprotocol.com/protocol/v1/overview), [MCP specification](https://modelcontextprotocol.io/specification), [Agent Skills specification](https://agentskills.io/specification): fuentes públicas verificadas el 15/12; fijar versiones y revisar licencias al implementar. Compatibilidad real se prueba por versión, no por publicidad.
- La investigación previa abrió 62 entradas del índice, varias por fragmentos. No se acredita lectura íntegra línea por línea de todas las subpáginas, ni prueba del producto. Esta especificación es un diseño original basado en requisitos discutidos, no un resumen exhaustivo ni reproducción de sus docs. Cualquier función de referencia no suficientemente verificada queda como propuesta propia.

## 15. Adenda de arquitectura — investigación de repositorios públicos (15/12/2026)

Decisión del propietario: mantener implementaciones originales de inteligencia en Rust, incorporar las mejoras siguientes como refinamientos de IDs existentes y utilizar skills.sh, no escribir una colección propia. Este documento autoriza dirección de diseño, no iniciar G4/G5, instalar herramientas, consultar proveedores o ejecutar nuevos candidatos.

### 15.1 Agent Host, carga diferida y límites de proceso (G4-I04)

Evaluar un host supervisado en proceso hijo, iniciado únicamente al crear una sesión propia autorizada. Preferencia inicial: stdio privado con handles heredados explícitos, envelopes versionados, request_id/run_id, framing acotado, timeout, cancel y handshake; named pipes con ACL/autenticación sólo si la necesidad se demuestra. Separar canal protocolario de stderr; no secretos en argv ni logs. Una sola autoridad de escritura SQLite: reutilizar el worker actual y exponer servicios estrechos al host, no abrir un segundo escritor. Mantener GPUI independiente del runtime; carga diferida de proveedores, índice y memoria. Job Objects/RAII supervisan ciclo de vida, no son sandbox. No daemon permanente, servidor escuchando red, reconexión a procesos vivos ni ejecución tras cerrar la app. Comparar host vs librería embebida con RAM privada de app e hijos, arranque hasta ventana/interactive y fallo aislado; documentar elección en ADR antes de fijar arquitectura física. Host caída → runs Interrupted/OutcomeUnknown; no reejecución implícita.

### 15.2 Session Event Journal y recuperación (G4-I04/I08)

Eventos tipados, secuencia por sesión, IDs de run/turn/tool, revisión, timestamps y estado. Journal transaccional con proyección de metadatos, deduplicación de IDs, checkpoint lógico y retención acotada. Transcripciones, prompts, argumentos/resultados sensibles opt-in separado; no persistir secretos ni razonamiento privado. No asumir que replay de eventos reejecuta acciones: sólo reconstruye estado. Recuperación de turnos externos únicamente si el protocolo la soporta; operaciones de escritura inciertas exigen reconciliación. Probar crash entre ack y commit, eventos duplicados/tardíos, schema futuro, truncamiento y migración fallida.

### 15.3 File Intelligence y memoria diferenciada (G4-I02/I06; G6-I01/I02)

Tres almacenes lógicos: preferencias aprobadas (SQLite v3 existente); conocimiento de proyecto (índice derivado y regenerable); evidencias de trabajo (referencias verificadas). No convertir contenidos de repositorio en preferencias ni políticas. Un servicio comparte identidad real de archivo, revisiones y lecturas acotadas entre Explorer, Code Viewer, Git y Context. Indexación incremental de dirty tree, cambios, renombres y borrados; respetar raíces autorizadas, exclusiones sensibles, ignore, enlaces y reparse points; revalidar ACL/identidad al leer, no cachear permisos. Debounce, colas acotadas, cancel, rescan cuando watcher pierde eventos; no indexar automáticamente toda la máquina. Primera etapa textual: evaluar FTS5, búsqueda literal y símbolos; luego chunk por límites de tokens/bytes y estructuras sintácticas (Tree-sitter candidato), embeddings locales opcionales tras aprobación y evaluación. Búsqueda híbrida: scope antes de ranking, resultados con file/revision/range/source, deduplicación y presupuesto, no mezclar proyectos. Índice invalidado al borrar o cambiar permisos. No adoptar lowdb, servicio de Langbase ni requerir commit para indexar. Evaluar notify/ignore/grep-searcher y licencias antes de dependencias. Pruebas de dirty tree, Unicode, junction, rename, watcher overflow, secretos excluidos y recuperación; medir coste/RAM incremental y precision@k/recall@k.

### 15.4 Decision Engine (G4-I06/I07, avanzado G6-I01)

Interfaz propia de clasificación acotada, sin depender de Agr/Jev/Taste: DecisionInput {scope, task, evidence_refs, allowed_labels}; DecisionResult {label_or_abstain, provenance, evidence_refs, optional_calibrated_score}. Usar reglas deterministas primero, MockClassifier y opcional salida estructurada de un modelo autorizado. No inventar porcentajes: si no hay calibración, score None. Aplicaciones: propuesta de memoria, relevancia, routing y recomendación de progreso. Modelos no son autoridad de seguridad; no pueden aprobar ni elevar permisos, alterar presupuesto, decidir que un test pasó o desbloquear ejecución. Corpus sintético etiquetado, train/test separados si se entrena; medir precision/recall, falsos positivos, abstención y calibración con métricas apropiadas. Agr-flash sólo referencia de investigación; ningún peso, SDK ni API integrado.

### 15.5 Continuation Engine (G4-I07/I11)

Integrar al Goal Engine y scheduler existente, no crear segundo loop. Al fin natural del turno, evaluar criterios objetivos y evidencia actual; estados Complete, ContinueEligible, NeedsUser, Blocked, BudgetExhausted, Cancelled. Continuar sólo si el usuario habilitó esa modalidad, el objetivo sigue vigente, hay criterio pendiente accionable, progreso verificable desde intento previo, presupuesto y permiso efectivos. Tope inicial propuesto de dos continuaciones por objetivo dentro del presupuesto global, no elevarlo automáticamente. No continuar al cancelar, esperar aprobación, necesitar información, perder conexión con efecto incierto, repetir misma acción sin avance, vencer presupuesto o fallar verificador. Criterio desconocido no es PASS; no forzar reintentos por falta de evidencia. Revalidar cada operación; registrar motivo y evidencia. External adapters sólo si admiten nuevo turno explícito conforme consentimiento; no automatizar TUI por scraping. Pruebas adversariales: stop humano, progreso simulado, no-op, fallo, duplicados, grant vencido, dependencias fallidas, límites.

### 15.6 Skills.sh: integración interoperable, no catálogo propio (G4-I10)

Tres capas diferenciadas: directorio externo skills.sh; formato Agent Skills (SKILL.md + YAML/Markdown y recursos); gestor/loader nativo de RyftCode. No copiar el catálogo, crear skills de producto, alojar mirror ni ejecutar Command Code. Las habilidades locales que el usuario ya posea se pueden importar. El CLI oficial vercel-labs/skills declara MIT; cada habilidad y recurso tiene licencia independiente.

Diseño inicial local-first: acción Open skills.sh abre navegador externo; importar URL/archivo de fuente autorizada o descubrir instalaciones existentes con consentimiento; modo offline conserva habilidades aprobadas. Evaluar CLI oficial como proceso opcional supervisado y versión fijada, sólo tras aprobación de instalación/red; no convertir Node/npm/npx en dependencia obligatoria ni ejecutar `npx ...@latest` automáticamente. Alternativa Rust: resolver repositorio y revisión, descargar sólo archivos necesarios a staging mediante servicio seguro autorizado, validar y copiar atómicamente; no reimplementar un marketplace. Verificar licencia y capacidad de cada fuente, sin usar endpoints privados.

La API documentada https://www.skills.sh/docs/api usa OIDC de Vercel para acceso autenticado; no se verificó acceso de escritorio sin ese requisito. No incrustar token, compartir credenciales, hacer scraping ni imponer backend Vercel. Búsqueda nativa remota sólo si existe vía oficial autorizada y verificable; fallback navegador/CLI/import local. Audits del directorio son señales auxiliares, no certificación ni sustituto de revisión local. Telemetría RyftCode off por defecto; comprobar opciones del CLI (algunas variables también desactivan consultas de auditoría), no confundir ausencia de audit con PASS.

Compatibilidad: adoptar `.agents/skills/<name>/SKILL.md` como raíz de proyecto candidata para agente propio, sólo con consentimiento de compartirla con otros runtimes; almacén privado en `%LOCALAPPDATA%/RyftCode/skills/` para instalaciones no compartidas. Codex/OpenCode figuran con `.agents/skills/` de proyecto; Claude Code `.claude/skills/`; Gemini CLI `.agents/skills/`. No prometer soporte oficial `--agent ryftcode`: no figura en lista consultada. Evaluar `universal` y proponer soporte upstream futuro; comprobar versión, rutas y descubrimiento efectivo por agente antes de afirmar compatibilidad. No modificar configuraciones de agentes ajenos ni instalar en todos con `--all`. Los externos aplican sus políticas y pueden cargar contenido automáticamente de su raíz: advertir antes de compartir y mantener integración externa opt-in.

Contrato de importación: SkillId (source + nombre + revisión), origen, ruta relativa, digest de árbol y licencia; scope local/proyecto/usuario, agent targets, estado InstalledDisabled/Reviewed/Enabled/UpdateAvailable/Blocked, revisión de política y timestamp. Staging sin ejecutar: validar rutas y nombre, YAML seguro sin tags/aliases no acotados, límites iniciales propuestos 64 KiB SKILL.md, 200 archivos, 10 MiB total, profundidad 8; rechazar traversal, colisiones case-fold Windows, symlinks/junctions, ADS, archivos especiales, ejecutables no revisados y archives expansivos. Preservar licencia y hash de contenido; actualizaciones muestran diff, requieren consentimiento y re-revisión; instalar no equivale a habilitar. No activar skills automáticamente desde repo no confiable ni por prompt; scripts sólo con permiso puntual e aislamiento real, nunca por frontmatter `allowed-tools`. Carga progresiva: metadatos mínimos; leer instrucciones sólo al elegir una skill habilitada y referencias concretas bajo presupuesto; tratar contenido como datos no confiables. No permitir que una habilidad cambie política, lea secretos o envíe datos fuera de scope.

UI GPUI en Settings → Skills: Installed / Browse (enlace externo o catálogo oficial si autorizado), búsqueda local, autor/origen, licencia, versión/digest, scope, agentes compatibles verificados, revisión, enable/disable/remove/update. Composer permite seleccionar habilidades habilitadas del proyecto sin nueva barra permanente; cada envío respeta manifiesto de contexto y consentimiento. No inventar resultados de auditoría o instalaciones.

Aceptación G4-I10: importar fixture local válido, rechazar traversal/symlink y YAML inválido, preservar originales al fallar, actualización con cambio de hash invalida revisión, offline/online explícito, ningún script se ejecuta durante discovery/install, no fuga entre proyectos, carga acotada, no elevación de grants, compatibilidad real opt-in por agente y versión, pruebas de cancelar/error/red/telemetría. No descargar ni instalar skills reales durante G3.

### 15.7 Workbench, gateway y RyftCode Bench (G4-I03/I09/I11)

Reutilizar pane tree, chat, cambios, archivos y Settings; incorporar Plan/Context/Goals/Memory como vistas contextuales. No rediseñar R5. Gateway según capacidades negociadas y formatos oficiales; auth opcional sólo donde proveedor lo admite, precios/usage N/A si no informados, límites payload (incluidas imágenes), retry/backoff acotado, no reenviar indefinidamente adjuntos. Bench versionado: misma tarea/modelo/configuración/presupuesto, corpus propio con tests independientes, tokens reales o N/A, éxito, p50/p95, TTFT, latencia herramienta, cancelación, coste, RAM, seguridad y fallos; repetir variantes y preservar resultados negativos. No importar sesiones privadas ni reutilizar corpus sin licencia.

### 15.8 Release Engineering (G3 consolidación, G5-01/03/04/05/06)

G3: revisar manifest, gitignore, secretos y propuesta de primer commit (sin commit/push sin autorización); CI Windows independiente candidato, no transferir código ni instalar runners sin permiso; pruebas dirigidas para scroll largo, rutas Unicode, restore/migraciones, eventos/cancel y permisos. Validación física de R5 + Memory en candidato integrado específico; OpenCode real antes de Codex. G5: instaladores nativos, hash y firma de editor esperado, SBOM, procedencia, pruebas instalación/desinstalación y rollback compatible con SQLite, soporte y avisos privados. Actualización opcional sólo tras ADR y threat model, no bajar protección, no aceptar firma inválida, no eliminar Mark of the Web para evitar controles. Evaluar perfiles Cargo mediante mediciones; no modificar LTO/strip sin baseline y símbolos de diagnóstico.

### 15.9 Fuentes y alcance

- [BaseAI](https://github.com/CommandCodeAI/BaseAI), [retrieval](https://github.com/CommandCodeAI/BaseAI/blob/main/packages/baseai/src/memory/retrieve.ts) y [Git sync](https://github.com/CommandCodeAI/BaseAI/blob/main/packages/baseai/src/utils/memory/git-sync/handle-git-sync-memories.ts): referencias de RAG, no Taste ni dependencia.
- [Agr DESIGN](https://github.com/CommandCodeAI/agr/blob/main/DESIGN.md), [Jev Nudge](https://github.com/CommandCodeAI/cmd-mod-jev-nudge), [Pi provider](https://github.com/CommandCodeAI/pi-commandcode-provider), [benchmark](https://github.com/CommandCodeAI/benchmark-deepseek-v4.1-flash-rematch), [desktop releases](https://github.com/CommandCodeAI/desktop/releases): referencias públicas, no benchmark independiente ni implementación copiada.
- [skills.sh](https://www.skills.sh/), [CLI MIT](https://github.com/vercel-labs/skills), [agents](https://github.com/vercel-labs/skills/blob/main/docs/agents.md), [API](https://www.skills.sh/docs/api), [Agent Skills](https://agentskills.io/specification), [Command Code skills](https://commandcode.ai/docs/skills). Consultadas 15/12/2026; fijar versión y revisar condiciones al implementar. No se ha ejecutado CLI ni instalado habilidad ni probado API autenticada.
- G3-INTELLIGENCE-FOUNDATION.md, ADR 0007, roadmap(1).md: última baseline documental entregada. No se ha inspeccionado el repositorio local de RyftCode ni ejecutado pruebas nuevas.
