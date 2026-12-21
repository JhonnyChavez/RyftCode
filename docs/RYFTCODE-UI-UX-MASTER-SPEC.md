# RyftCode — UI/UX Master Specification

**Revisión 1.1 · 14 de diciembre de 2026 · Producto objetivo v0.3 (G3)**  
**RyftCode — Native Agent Workspace — Parallel by nature.**

## 1. Propósito y precedencia

Consolidar las 20 capturas de OpenCode entregadas por el propietario y el diseño de RyftCode G2-UI-R3 en una única referencia implementable. OpenCode inspira composición, navegación, conversación y revisión; Zed inspira la filosofía de aplicación nativa. RyftCode mantiene su identidad y aporta terminales reales, paneles mixtos y diferentes motores de agentes. No es un fork del frontend de OpenCode ni un IDE completo.

Este documento define el resultado objetivo; no certifica funcionalidades implementadas. Las dimensiones y comportamientos no observables en las capturas son decisiones de diseño propuestas para esta entrega. Usar el roadmap para dependencias y gates, ADR 0004/0005 para arquitectura y transición, y SEC-G1-001 para seguridad. En caso de conflicto con el código o documentación local más reciente, registrar la diferencia y reconciliar sin borrar evidencia ni relajar controles. G3 se desarrolla de forma condicionada; G4/G5 no se autorizan.

### Referencias visuales

Los archivos originales de las 20 capturas se incluyen en `reference/opencode-2026-12-14/`; su índice describe el elemento a reproducir, no el contenido de los proyectos que aparecen. No importar nombres de sesiones, datos, modelos ni archivos de esas capturas como datos de producción. No distribuirlas públicamente sin autorización.

| Referencia | Elemento observado | Resultado RyftCode |
|---|---|---|
| 01 | Inicio con proyectos y sesiones recientes | Workspace Hub, separado de Nueva sesión |
| 02 | Wordmark tenue y composer centrado | Nueva sesión conservando SVG RYFTCODE |
| 03–08 | Menú principal y seis submenús | Registro de comandos y menús nativos |
| 09–12 | Selector, gestor de modelos y conexión | UI según capacidades negociadas, autenticación oficial |
| 13–15 | Chat, cambios, árbol, abrir en | Coding workspace y documentos internos |
| 16–19 | Plan/Build, diff dividido/unificado, mostrar líneas | Modos reales y visor Git nativo |
| 20 | Contexto, consumo, mensajes y exportación | Context Inspector con datos verificables y privacidad |

## 2. Arquitectura no negociable

Windows x64 primero: Rust + GPUI + DirectX; Alacritty Terminal y ConPTY; SQLite/rusqlite y TOML/Serde; supervisor, Job Objects y RAII existentes. Inter para UI y Azeret Mono para código/terminal. Sin Electron, React, HTML/CSS, WebView, Chromium ni Tauri como runtime gráfico. macOS/Linux quedan para G5. No reescribir SessionManager ni introducir crates vacíos. Mantener las fronteras core, storage, terminal y app existentes; separar servicios cuando la necesidad esté demostrada. I/O, Git, exploración y protocolos fuera del hilo gráfico; colas acotadas y cancelación. No perder silenciosamente eventos importantes ni bytes VT.

## 3. Sistema visual

| Token | Valor inicial | Uso |
|---|---|---|
| canvas | #0A0A0A | Fondo principal |
| sidebar | #101010 | Navegación y terminal chrome |
| surface | #141414 | Superficies compactas |
| panel / composer | #171717 | Conversación, revisión, entrada |
| elevated | #1C1C1C | Popovers y diálogos |
| control | #242424 | Hover/control discreto |
| selected | #343434 | Selección; tabs #303030 cuando corresponda |
| border | #262626 | Divisores y contorno |
| text | #FAFAFA | Principal |
| secondary | #A3A3A3 | Texto secundario |
| muted | #858585 | Metadata, placeholder; revisar contraste |
| accent / hover / pressed | #FF5722 / #FF7043 / #E64A19 | Acción primaria, foco, identidad |
| success / warning / error / info | #22C55E / #F59E0B / #EF4444 / #38BDF8 | Estados verificables |
| muted wordmark | #191919 efectivo | SVG original RYFTCODE sobre canvas |

Usar tokens centralizados. La selección no depende únicamente del color. No aplicar doble opacidad al wordmark. No añadir otro logo brillante en el centro ni copiar el SVG de OpenCode. Rayo naranja y marca RyftCode pequeña en navegación/About. Sin gradientes, glass ni sombras decorativas; bordes sutiles. Fuentes: Inter 13 px UI, 14 px conversación (line-height 21–23), Azeret Mono 14 px terminal y código, alternativa JetBrains Mono únicamente configurable; comprobar carga, licencias, fallback CJK/emoji, combinantes y DPI. Tamaños lógicos: espaciado 4/8/12/16/24/32, iconos 16–18, área de interacción 28–36, radios 4–6 controles, 8 paneles, 12 composer. Divisores 1 px visual con hitbox ≥5 px; pane header ~27–30, status bar 24–28. Contraste de texto funcional objetivo 4.5:1; wordmark decorativo exento. Estados default/hover/focus/pressed/selected/disabled/loading/error con tooltips; foco visible, no depender solo del hover. Sin animaciones continuas.

## 4. Shell global y navegación (G3-UI-02/03)

Una barra superior compacta (~38–42 px), cuando GPUI/Win32 lo permitan sin comprometer drag, resize, hit-testing, Alt+Space, Snap Layouts, minimizar/maximizar/restaurar/cerrar, teclado ni accesibilidad. Si falla alguno, mantener barra de título nativa y barra interior R3 compacta, registrar deuda. Menú hamburguesa, botón Workspace Hub (cuadrícula), tabs de primer nivel, + nueva sesión, herramientas contextuales y botones de ventana. Tabs con icono tipo/proyecto, título elidido, tooltip completo, cerrar, overflow, navegación y reordenación. No confundir tab de sesión con tab interna de documento. Home no muestra controles de split inaplicables. Sidebar opcional resizable 200–340 (248 inicial); conservar preferencias del usuario; instalaciones nuevas en Nueva sesión con sidebar colapsada. No ocultar acceso a procesos vivos.

R5 utiliza un único botón de cuadrícula para el Hub en el shell. Nueva sesión, Hub, Conversación/Coding y Review tienen visibilidad lateral independiente en memoria. Terminal y Parallel conservan la preferencia local existente y su barra de actividad cuando la navegación está visible. El modo unificado de 40 px usa hit-testing de GPUI/Win32 y queda optativo para aceptación física. El valor predeterminado usa la decoración Win32.

### Menú principal / command registry

Menús con submenús en cascada, teclas, hover/focus, estado enabled derivado del contexto. Misma acción desde menús, palette, botones y shortcuts. Esc cierra submenú/menú, devuelve foco; flechas, Enter y ratón. Las operaciones no implementadas se ocultan o se explican deshabilitadas; nunca devuelven éxito ficticio.

| Menú | Acciones |
|---|---|
| Archivo / File | Nueva sesión, nueva terminal, abrir proyecto, ajustes, nueva ventana si está soportada, cerrar ventana |
| Editar / Edit | Deshacer/rehacer, cortar, copiar, pegar, eliminar selección, seleccionar todo, según foco |
| Ver / View | Sidebar, terminal dock, árbol de archivos, cambios, palette, zoom de UI si soportado, pantalla completa |
| Ir / Go | Atrás/adelante, sesión anterior/siguiente, proyecto anterior/siguiente |
| Ventana / Window | Minimizar, maximizar/restaurar, cerrar con confirmación cuando aplique |
| Ayuda / Help | Documentación local, atajos, diagnóstico exportable con revisión, informar error si destino configurado, About |

Atajos: mantener los actuales (`Ctrl+Shift+T`, `Ctrl+Shift+P`, `Ctrl+Shift+E`, otros registrados). Propuestas a evaluar: Ctrl+O abrir proyecto, Ctrl+, ajustes, Ctrl+B Hub/sidebar según contexto sin ambigüedad, F11 fullscreen, Ctrl+` dock, Ctrl+\ árbol, Ctrl+[ / Ctrl+] navegación. No reasignar a ciegas. Ctrl+C en PTY conserva interrupción; copiado sigue contrato de selección/atajos de terminal. Ctrl+V, Ctrl+A, teclas TUI, IME y paste no son absorbidos por un menú global inaplicable. Mostrar atajo real y resolver conflictos. Abrir palette no ejecuta acciones; Enter ejecuta la seleccionada, Esc restaura foco. No replicar acciones web de recarga o devtools sin equivalente nativo.

## 5. Workspace Hub (G3-UI-01)

Pantalla de inicio de administración distinta de Nueva sesión. Se abre desde cuadrícula sin cerrar sesiones ni reiniciar procesos. Superficie #171717 con dos columnas en pantallas amplias: proyectos a izquierda (aprox. 25–30%, 260–340 px), sesiones recientes a derecha (resto), área central con ancho máximo ~1200–1320. Margen adaptable 24–64. En ventana estrecha, mostrar lista de proyectos y detalle por navegación, sin scroll horizontal forzado. Encabezado Projects con añadir carpeta, icono inicial/color determinista del proyecto (sin descargar iconos), nombre, selección y menú contextual. Archive, Settings y Help accesibles. Búsqueda por nombre y filtros por tipo/estado, recientes ordenados por actividad local verificable; no buscar contenidos no persistidos. Mostrar conversaciones, terminales y workspaces guardados con iconos, estado, fecha y proveedor cuando conocido. Nueva sesión usa proyecto elegido; selección de proyecto no lanza nada. Rename/Archive/Remove con semántica existente; desvincular nunca borra carpetas. Abrir sesión viva enfoca; restaurar sesión interrumpida muestra estado y acciones explícitas; reanudar conversación solo si soporte y autorización. Sin proyectos: CTA Open folder; sin sesiones: New session; búsqueda sin resultados y error de storage diferenciados. No duplicar DB ni índices de sesiones.

La búsqueda de recientes es un campo nativo integrado, con filtro por título del proyecto seleccionado o de todos los proyectos. El orden usa eventos fechados disponibles localmente. Para terminales toma el fin del proceso o la creación si el final no consta. Para conversaciones toma la creación registrada. El orden por actividad de un turno requiere un timestamp estructurado. En un cliente estrecho R5 apila las dos listas como primer paso de adaptación.

## 6. Nueva sesión (G3-UI-04/05/06)

Conservar G2-UI-R3: canvas oscuro, wordmark original geométrico RYFTCODE, altura ~90–140 en viewport de referencia, ancho óptico del composer, tono efectivo #191919. Grupo visual centrado en ~48% de altura disponible; separación wordmark→composer 40–48, composer→proyecto 28–36. Composer 720–900 px máx. y 110–132 inicial, adapta ancho y crece con entrada multilínea hasta límite con scroll interno. Padding 16. No catálogo permanente, rutas largas ni título administrativo. Proyecto con icono y chevron centrado debajo; tooltip ruta legible y Open folder. Rama únicamente si Git la confirma. Al cambiar proyecto, preservar draft según identidad; no mover el cwd de un agente existente.

Dos modalidades explícitas: **Conversation** (prompt, agente estructurado, modelo, modo, configuración, adjuntos/contexto cuando soportados) y **Terminal** (nombre, shell/CLI, perfil, cwd, destino). Botón + abre acciones disponibles; flecha naranja solo habilitada si requisitos válidos, Send/Launch con tooltip; Stop durante turno activo. Un solo envío, no lanzar la TUI y la conversación a la vez. No enviar automáticamente al seleccionar modelo/proyecto ni restaurar. Enter envía según preferencia, Shift+Enter nueva línea, nunca enviar durante composición IME. Ctrl+Enter como alternativa si registrada. Terminal usa su contrato original, no el prompt conversacional. Custom CLI conserva validación de ejecutable/argumentos y restricciones actuales de .cmd; no ampliar soporte sin pruebas.

En R5 se prioriza Conversation si la detección local confirma un ejecutable compatible y la persona todavía no ha elegido modo ni comenzado a nombrar una terminal. Elegir modo solo cambia el compositor. Send requiere un borrador no vacío y los demás requisitos locales. En Terminal el nombre sigue siendo opcional. El shell predeterminado usa el nombre PowerShell cuando el campo queda vacío.

En Conversation, selector de modo (Build/Plan u opciones realmente negociadas), motor, modelo y configuración/variante cuando exista. Mostrar controles compactos, popover hacia arriba/abajo según espacio. Modelos ausentes: N/A o selección no disponible, no inventar nombres ni precios. Draft local en memoria por defecto; error preserva texto y ofrece reintento explícito sin duplicar turno.

## 7. Agentes, modelos y proveedores (G3-UI-05 a 08)

Separar `AgentRuntime` (OpenCode ACP, Codex App Server, CLI), proveedor de inferencia, modelo, modo/variante, perfil local y credencial. Un modelo de OpenAI disponible a través de OpenCode no equivale a una sesión Codex. Una API compatible con OpenAI no aporta por sí sola herramientas de agente.

- **Agent selector:** nombre/icono, modalidad, detección/version/auth/capacidades por separado; ejecutable encontrado no significa autenticado. OpenCode ACP y Codex App Server solo cuando estén implementados y habilitados; Codex CLI, Claude Code, OpenCode CLI, Gemini CLI, PowerShell, CMD y custom según detección en Terminal. Otros adaptadores estructurados quedan fuera del compromiso G3 hasta verificación.
- **Model selector:** búsqueda, grupos según catálogo real del runtime, check seleccionado, nombre elidido y tooltip, teclado/scroll, refresh explícito, error y catálogo vacío. Mostrar proveedor/variante, coste o Gratis únicamente si fuente real lo acredita. Si protocolo solo informa modelo actual, mostrar solo lectura. Cambiar durante turno solo si permitido, sin reiniciar ni afectar otras sesiones; confirmar respuesta del proveedor antes de actualizar selección.
- **Manage models:** filtros, switches de visibilidad locales por runtime/proveedor/ID estable, no confundir favorito/visible con habilitación remota; no desconectar proveedor al ocultar modelo. Si catálogo no expuesto, vista explicativa sin listas ficticias.
- **Connect provider:** catálogo de métodos realmente soportados, búsqueda, conectado/desconectado/error/desconocido. Priorizar autenticación oficial del agente. API key directa, OAuth, OpenAI-compatible, OpenRouter, Ollama y otros solo si existe contrato documentado y probado; no inventar conectores ni prometer catálogo completo. No copiar tokens de otros CLIs. Secretos propios en almacén seguro del OS, campo enmascarado, no logs/SQLite/TOML/argv. OAuth oficial y callback validado cuando corresponda. No ejecutar login, consulta remota o envío de archivos sin acción/autorización aplicable. Conexiones futuras no bloquean G3 si no son requisito original de OpenCode/Codex.

## 8. Conversation View (G3-UI-10)

Panel izquierdo ~35–45% en Coding, redimensionable; mínimo orientativo 320 px cuando hay espacio. Header con título, icono de estado verificable, acceso Context, menú contextual (renombrar, copiar ID, ocultar vista, archivar/terminar según soporte y confirmación). Mensajes usuario alineados a derecha, burbuja discreta; asistente a izquierda, sin caja innecesaria. Metadatos de modo/modelo/fecha solo si disponibles; acción copiar. Timeline virtualizado con streaming incremental, Markdown nativo: títulos, párrafos, listas, citas, énfasis, tablas, links y código inline/bloques con copiar. Render pasivo, sin HTML ejecutable ni imágenes remotas automáticas. No ejecutar contenido de mensajes. Links externos con confirmación cuando corresponda. No reconstruir timeline completo por delta. Auto-scroll solo cuando usuario está al final; botón jump to latest si desplazado. Tool cards expandibles con estado, descripción y salida limitada que el proveedor exponga; no mostrar razonamiento privado ni inventar eventos.

Composer fijo al fondo del panel, no superponer mensajes: reservar altura en layout, scroll propio; reutilizar componente de Nueva sesión. `/` y `@` solo con acciones verificadas; selección de archivo no adjunta ni transmite sin consentimiento. Stop solicita cancelación estructurada y muestra Cancelling hasta respuesta o error; correlación de sesión/turno, descartar eventos tardíos correctamente sin perder datos de otros turnos. Desconexión no es éxito. Las aprobaciones positivas permanecen deshabilitadas en la situación actual; mostrar rechazo/cancelación ofrecidos y alcance declarado no verificado. No confundir actividad del proceso con actividad del agente.

## 9. Mixed Workspace y presets (G3-UI-10)

Una pestaña principal puede contener árbol de paneles y grupos de documentos internos. Tipos Terminal, Conversation, FileExplorer, Changes, CodeViewer, DiffViewer, Context (extender contratos existentes sin duplicar). PaneId independiente de TerminalSessionId, ConversationId, AgentSessionId, DocumentId y ProjectId. Una vista no es dueña de proceso. Mantener un único escritor/owner de entrada por sesión. Split right/down, resize, maximizar/restaurar, mover, ocultar/reabrir, cierre, foco y persistencia; cerrar panel no mata sesión sin acción explícita. No reiniciar al mover, reordenar, cambiar preset o navegar. Migrar layouts existentes sin pérdida ni autoejecución; mantener límites actuales de árbol/sesiones. Context es panel/documento, no proceso.

| Preset | Distribución inicial |
|---|---|
| Coding | Conversación 36–42% izquierda; área revisión derecha; árbol opcional 200–280; dock terminal opcional ~30% altura, oculto inicial si no hay terminal |
| Review | Changes 220–300 izquierda; diff/visor resto; conversación y terminal accesibles bajo demanda |
| Parallel | Árbol libre; hasta cuatro paneles iniciales sugeridos, combinables; nunca inicia agentes por sí mismo |
| Terminal | Layout G1/G2 con terminales reales, pestañas y splits existentes |

Cambiar preset reubica vistas; no duplica sesión, no cambia proyecto ni permiso, no cancela turno. Document area derecho con tabs Changes (contador real), archivos abiertos, Context, + abrir archivo, botón árbol, Open in. Permitir ocultar árbol para ampliar diff, independientemente de sidebar global. En pantallas estrechas colapsar árbol/dock antes que conversation; permitir maximizar y cambiar de vista si no caben ambas. Status bar contextual muestra contadores reales, proyecto/rama si disponible y transporte; Home puede ocultarla si conserva estados importantes accesibles. Terminales conservan render, truecolor, selección, scrollback, ConPTY, VT, Unicode y supervisión.

## 10. File Explorer y Code Viewer (G3-07 / G3-05b)

Árbol de raíz autorizada, carga perezosa y virtualización, iconos por extensión (fallback), búsqueda por nombre con límite y cancelación, expandir/colapsar, refresh, copiar ruta, abrir documento. Ocultos/ignorados según preferencia explícita. No seguir symlinks/junctions ni reparse points fuera de raíz; validar identidad al abrir, manejar TOCTOU y errores, no presentar esto como sandbox. Leer fuera del hilo UI, limitar profundidad/entradas/tamaño y memoria, cancelar resultados obsoletos al cambiar proyecto. Rutas Windows Unicode, espacios, UNC/extendidas: identidad interna intacta, presentación legible.

Visor de solo lectura inicial: tabs internas, breadcrumb, números de línea, selección, copiar, búsqueda literal anterior/siguiente, scroll horizontal/vertical, wrap opcional, errores/binary/archivo demasiado grande. Syntax highlighting nativo con biblioteca Rust evaluada; Rust, TS/JS, JSON, TOML, Markdown, Python y Dart como objetivo útil de referencias, fallback texto plano. No ejecutar código ni cargar macros/plugins del proyecto. Sin edición, LSP o guardar cambios en G3 inicial. Datos sensibles como .env no se adjuntan automáticamente, no se registran en diagnóstico.

## 11. Git Changes y Diff Viewer (G3-07)

Git CLI con argumentos estructurados, delimitación NUL cuando aplique, sin shell, timeouts, límites, cancelación; no external diff/textconv ni helpers ejecutables no autorizados. Revisar configuración repo/filters/fsmonitor y evitar operaciones con efectos secundarios inesperados. No modificar staging/index ni working tree por revisar. Manejar repo sin HEAD, detached, no Git, conflictos, rename, binarios, untracked, staged/unstaged y archivo con ambas clases sin colapsar diferencias. Distinguir diff HEAD→index, index→working tree, untracked; etiquetas claras. No fabricar estadísticas ni atribuir cambios a un agente. Refresh explícito, observación de cambios solo acotada/debounced si se implementa.

Changes muestra contador de archivos distintos y sumas +/− verificables (N/A si no medibles), filtro, árbol agrupado por ruta y estado; selección sincronizada con visor. Diff header nombre/ruta/estado y estadísticas por archivo, navegación anterior/siguiente archivo y hunk, toggle Unified / Split, show all lines / fold unchanged. Unified con números de ambas versiones cuando corresponda; Split dos columnas con alineación por hunk y filas vacías, scroll vertical sincronizado, wrap alineado o scroll horizontal coherente. Agregadas verdes, eliminadas rojas con signos +/−, contexto neutral; color nunca única señal. Expandir contexto real de fuentes correctas y snapshot coherente; si cambia archivo invalidar/recalcular. No inventar líneas ocultas. Copiar texto seleccionado; binarios como estado informativo; output truncado con indicación. No aplicar/revertir/aceptar hunks, ni reset/clean/checkout/push/merge automático. Worktrees opt-in según G3-07 original y G4 posterior, conservar dirty worktree y confirmar operaciones; no sandbox.

## 12. Context Inspector (G3-UI-11, auxiliar de G3-04/05)

Acceso en encabezado de conversación y tab interna. Dos columnas adaptables: sesión, agente, proveedor, modelo, mensajes, fechas, estado, tokens entrada/salida/cache/razonamiento como métrica agregada si reportada, contexto máximo/ocupado, coste y fuente. Distinguir tokens acumulados de ocupación actual; no dividir total acumulado por límite para inventar porcentaje. Desglose/barra solo si se conocen componentes coherentes del mismo denominador. N/A no equivale a 0; no afirmar Gratis sin evidencia. Coste real o estimado identificado con moneda, método y periodo, únicamente con datos completos. No mostrar razonamiento privado. Export session/logs: acción explícita con vista previa, selección de contenido y advertencia sobre datos sensibles, redacción por defecto, destino local elegido; sin envío remoto. Raw messages solo si datos permitidos y disponibles, no habilitar almacenamiento de conversaciones por defecto.

## 13. Open in y Settings (G3-UI-09/12)

Open in: File Explorer del OS, VS Code, Cursor, Zed, PowerShell, Sublime y otros únicamente si detectados/seleccionados de forma confiable; RyftCode Terminal como opción local y Copy path. No lanzar comandos del contenido o del repo; ejecutar paths/args validados con acción explícita, sin elevar privilegios. No instalar editores automáticamente. Distinguir abrir carpeta vs archivo. Settings Center en superficie dedicada: General, Appearance, Terminal, Agents/Models, Keyboard, Privacy/Security, About; solo categorías funcionales. Usar contratos TOML existentes, fuentes/tamaño/scrollback aplican según comportamiento real, preview sin proceso nuevo, mensajes de validación, salvar/cancelar coherente. Preferencias de idioma: inglés vigente, español preparado por recursos/i18n y completar según alcance, sin bloquear primera integración por traducción. No permitir desactivar restricciones obligatorias. Archive, notificaciones locales y comandos existentes siguen accesibles.

## 14. Estados, privacidad y accesibilidad

Estados explícitos loading/empty/unavailable/error/blocked/stopped/interrupted/restored. Proceso Running no significa agente Thinking. Estado de tarea Unknown si sin eventos fiables. Notificaciones G3-06 basadas en eventos normalizados, no contenido sensible. Persistir metadatos mínimos e IDs/layout versionado; prompts, respuestas, scrollback, secretos, PID no persistidos por defecto. Historial adicional opt-in; proveedor puede guardar su historial. No restablecer automáticamente procesos o enviar consultas al reabrir. Navegación teclado y orden de foco, labels/tooltips, UIA según capacidad real; documentar limitaciones. Validar 1280×720, 1440×900, 1920×1080 (dimensiones de referencia) y DPI físico 100/125/150/200; no mezclar px físicos con lógicos. No clipping de status bar, tabs o composer; scroll/overflow cuando corresponda.

## 15. Matriz de aceptación visual y funcional

| ID auxiliar | Evidencia requerida |
|---|---|
| G3-UI-01 | Hub con dos proyectos reales de fixture, recientes, búsqueda, sesión viva y restaurada; sin spawn por navegación |
| G3-UI-02 | Chrome compacto y tabs, overflow, native resize/snap/foco; fallback documentado |
| G3-UI-03 | Seis menús, teclado, acciones disabled, Ctrl+C VT intacto |
| G3-UI-04 | Nueva sesión en dos modalidades; wordmark y composer centrados en tres tamaños; prompt no simulado |
| G3-UI-05 | Agentes y estados detectados; seleccionar sin lanzar |
| G3-UI-06 | Catálogo real o estado explícito no disponible; cambio confirmado, no modelos hardcoded |
| G3-UI-07 | Visibilidad de modelos persistida sin cambiar catálogo remoto |
| G3-UI-08 | Auth oficial soportada, no secretos en logs/DB; flujos no disponibles indicados |
| G3-UI-09 | Settings y palette funcionales, preferencias válidas y restauradas |
| G3-UI-10 | Chat+Changes+diff+terminal real, switch presets preserva identidad, scroll/foco/cierre |
| G3-UI-11 | Métricas reales o N/A, contexto no confundido con acumulado; exportación explícita |
| G3-UI-12 | Open in detectado, args seguros, Copy path y error recuperable |
| Transversal | Pruebas regresión, fixture Git temporal, rutas/junction/symlink, Unicode, archivos grandes, cancelación, no autoejecución; screenshots reales autorizados, nunca mock como evidencia |

Capturas objetivo en `docs/reports/evidence/g3-ui/`: hub, nueva sesión, menú principal y submenús, selects, settings, conversación, árbol, cambios, diff split/unified/expandido, context, open-in, 4 presets, ventana pequeña/maximizada, DPI. Distinguir fixture visual de conexión real. No declarar aceptación visual sin propietario. Objetivos de rendimiento históricos (40–80 MiB idle app sola, arranque <1 s SSD, CPU idle <1%, 60 FPS, p95 tecla→presentación <50 ms, 20+ sesiones) no son resultados actuales; medir en entorno autorizado, separar hijos, sin inventar FPS o latencia.

## 16. Fuera de alcance y gates

G3 no incluye orquestación DAG, edición completa, LSP, extensiones, cloud obligatorio, updater ni sandbox fuerte de producto. G4/G5 se conservan. La matriz de permisos real y contraste independiente siguen bloqueados. No levantar SEC-G1-001 por scan local, hash o pruebas. No abrir nuevo candidato sin criterios y autorización; no desactivar Defender, exclusiones ni recuperar cuarentena. Reutilizar laboratorio ya preparado, no crear otro. G3-02 sigue después del hito real OpenCode según ADR 0005. Desarrollo de revisión y UI independiente en paralelo no equivale a aprobación técnica. Ver roadmap y prompt de ejecución incluidos.

## G3-UX-R6

**Revisión 1.2 propuesta por R6.0.** Las secciones anteriores conservan la referencia histórica. Esta revisión precisa la dirección de las superficies R6 y entra en implementación con aprobación del propietario. Los IDs oficiales, condiciones de ADR 0005/0006/0007/0008 y SEC-G1-001 siguen vigentes. [Auditoría](reports/G3-UX-R6-AUDIT.md) · [Propuestas y secuencia](reports/G3-UX-R6-IMPLEMENTATION.md)

### Sistema de diseño y shell

Aplicar los tokens de §3 a partir de `native/theme.rs`, que hoy conserva variantes con distintos usos. Canvas #0A0A0A para la interfaz R6, panel #171717, Control #242424 y Selected #343434. El PTY conserva su propio fondo y paleta ANSI. Mantener Inter para interfaz, Azeret Mono Regular para terminal/código y el wordmark geométrico original. Usar naranja en enfoque, marca y acción primaria. Usar texto oscuro sobre el botón naranja. Diferenciar espera de entrada mediante azul #38BDF8 y aprobación mediante ámbar #F59E0B, con estado textual o icono accesible.

Reutilizar GPUI para botones, tooltips, selectores, menús, búsqueda, pestañas, diálogos, toggles, divisores, árboles, scroll y estados. Usar iconografía Lucide compatible solo con procedencia y licencia registradas o activos propios existentes. Objetivo de contraste de texto normal 4.5:1. Orden de foco determinista. Cada icono funcional ofrece tooltip, nombre accesible y atajo cuando exista. Si faltan píxeles lógicos, mover acciones secundarias a overflow conservando su disponibilidad por teclado.

El shell mantiene la decoración Win32 por defecto y el título unificado como opción sujeta a aceptación R5. Menú, barra, atajos y paleta comparten comando, disponibilidad y handler. Hub y Nueva sesión tienen destinos separados. Abrir Hub, seleccionar proyecto/modelo o restaurar layout conserva sesiones y procesos. Cambiar a un layout compacto puede ocultar panes sin reiniciar sus procesos ni alterar su identidad.

### Hub, conversación y revisión

Hub presenta proyectos, búsqueda, recientes, activas, restauradas y acceso a Archive. Toda fila conserva la identidad registrada. Desvincular un proyecto conserva la carpeta física y los procesos. La confirmación identifica metadatos y memorias de proyecto/módulo que elimina. Nueva sesión conserva el compositor centrado. Conversation muestra agente, modelo, modo y razonamiento solo según capacidades. Terminal muestra shell/CLI, perfil y lanzamiento local. Adjuntos solo mediante contrato soportado y acción explícita.

Conversation reserva el espacio del compositor fuera del scroll del historial. Streaming incremental, Markdown nativo, copia de bloques, herramientas expandibles, permisos y cancelación ganan presentación guiada por eventos normalizados. Archivos modificados y atribución se muestran cuando existen datos correlacionados. El Context Inspector presenta tokens por tipo y distingue acumulado de ocupación actual. Valores desconocidos se muestran como N/A. Mantener contexto local y uso de Memory explícitos.

Review conserva un panel inicial de 220–280 px lógicos, con diseño adaptable por ancho disponible. El grupo y la ruta identifican la selección. El conteo corresponde a rutas únicas observadas y el aviso de cobertura parcial sigue visible. La barra ofrece anterior/siguiente y posición «Cambio n de N» derivada del documento, modos unificado/paralelo, búsqueda, actualización, visibilidad de paneles, terminal inferior y overflow. Los gutters permanecen fijos. Diff paralelo conserva scroll vertical común y horizontal por columna. El wrap configurable requiere medir filas, mantener alineación y validar listas grandes. Código y Git siguen en modo lectura.

### Settings Center y capacidades

Destino dedicado con navegación lateral y búsqueda. En ancho estrecho, pasar de categorías a detalle por navegación. Cada preferencia activa requiere ID estable, tipo, valor inicial, validación, persistencia, alcance, efecto y reset. La primera entrega conecta el backend existente para apariencia de sidebar, terminal y notificaciones. Los destinos Memory y Agents reutilizan datos locales. El resto se activa cuando existe backend verificado. [Matriz de contratos](reports/G3-UX-R6-SETTINGS-MATRIX.md)

Usar proveedores y modelos negociados por el adaptador. La detección local no acredita autenticación. Los secretos propios requieren almacén seguro del sistema operativo. MCP necesita un contrato y autorización para ejecutar servidores. Skills integra el ecosistema externo en G4-I10 bajo ADR 0008. Memory conserva ámbitos, revisión y CAS. La selección y el uso de memoria en un agente requieren consentimiento y alcance explícito.

La revisión de UI/UX de R6 requiere aprobación expresa del propietario. La aceptación combina el protocolo manual, regresiones, medición reproducible y candidato identificado. OpenCode ACP real precede a Codex App Server. La validación local y el contraste independiente son comprobaciones distintas. [Matriz manual](reports/G3-UX-R6-MANUAL-ACCEPTANCE.md)
