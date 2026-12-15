# RyftCode — Brief UI/UX v1.0

La [especificación maestra de UI/UX](RYFTCODE-UI-UX-MASTER-SPEC.md) define el objetivo G3. Este documento conserva las reglas de identidad, terminal y accesibilidad ya adoptadas. Los IDs oficiales y las dependencias están en el [roadmap](roadmap.md).

G2 añade Home y una Activity Bar de 44 px lógicos al chrome de G1-UI. Conserva sidebar inicial de 248 px, encabezados de 27 px y divisores de 1 px. Los filtros usan estados de proceso observados y la Command Palette usa Ctrl+Shift+P. La recuperación presenta vistas detenidas. [Diseño vigente](workspace-design.md).

Estado: especificación propuesta para desarrollo, fase 02. Complementa `RYFTCODE-BRAND-v1.1.md`. No es una implementación ni una prueba de compatibilidad de GPUI. Nombre elegido para desarrollo; disponibilidad comercial pendiente.

## 1. Objetivo y referencia

Terminal nativa local-first para ejecutar shells y agentes de programación de distintos proveedores, observar su actividad y gestionar proyectos y sesiones sin perder la experiencia de una terminal real. Windows primero; preparar macOS y Linux. Stack candidato aprobado para prototipo: Rust, GPUI y `alacritty_terminal`. No introducir WebView/Electron ni reemplazar el motor gráfico sin documentar un bloqueo y justificar una decisión.

Referencia visual: imagen del usuario `HXlXtF5XoAAs98Z.webp` (2048 × 1224). Se observan una barra lateral oscura con New session, buscador y filtros All/Waiting/Working; agrupación por proyecto, iconos de proveedor, estados y tiempos; pestañas superiores; dos terminales con salida y diffs coloreados, entrada al pie de cada panel y una línea de estado por terminal; accesos pequeños y Archived abajo. Adoptar la densidad y distribución, no copiar marca, controles macOS ni supuesta arquitectura interna. Los diffs y prompts de un CLI en modo PTY son salida del proceso, no widgets que RyftCode deba inventar. Las medidas siguientes son decisiones de diseño, no mediciones de la captura.

## 2. Identidad y tokens

Usar el manual de marca actualizado como fuente única. Fondo #080808, sidebar #101010, superficies #141414/#1C1C1C, borde #262626, texto #FAFAFA/#A3A3A3, acento #FF5722. Azeret Mono para marca, terminal, diffs, títulos técnicos y métricas; Inter para controles y navegación; JetBrains Mono como alternativa. Fuente terminal 14 px lógica, ajustable; ligaduras apagadas; validar geometría, fallback Unicode y DPI. Separar paleta ANSI de tema UI. Iconos lineales SVG estilo Lucide; distinguir proveedores de marca propia.

## 3. Layout y composición

Ventana inicial 1440 × 900 unidades lógicas; objetivo mínimo de 900 × 600, probar en Windows con escalado 100/125/150/200 %. Usar titlebar/tabstrip compactos, que pueden compartir fila según plataforma y API; no reservar dos filas si no aportan valor. Altura 36–40, barra inferior 28, sidebar 248 (200–340 ajustable y colapsable), filas de sesión 44–52, divisores 1 lógico con área interactiva mayor. Margen terminal 6–10. No insertar dashboard, tarjetas gigantes ni decoración dentro del área útil. Ventana nativa con maximizar, minimizar, restaurar, arrastrar y cerrar; regiones interactivas no deben iniciar arrastre. Respetar preferencias del sistema y modos de pantalla completa.

Árbol de layout: `Window -> Titlebar/Tabstrip + Body(Sidebar, PaneTree) + Statusbar`. `PaneTree` representa hoja de terminal o vista estructurada y nodo de división horizontal/vertical con proporción persistida y clamping por mínimos. Pestaña = grupo de paneles; sesión = ejecución independiente; panel = vista de sesión. No duplicar proceso al mover una vista. No permitir dos escritores simultáneos de una misma sesión por defecto. Conservar foco, tamaño, scroll y selección al cambiar pestaña según capacidad. No truncar texto del terminal artificialmente: el grid y las aplicaciones TUI manejan el ancho. Para chrome, usar elipsis y tooltip. Al faltar espacio para splits, impedir uno nuevo o maximizar temporalmente; no destruir paneles existentes.

## 4. Inventario de vistas y prioridad

| Vista | Alcance |
|---|---|
| Welcome/empty workspace | MVP |
| Workspace + terminal PTY + tabs/splits | MVP |
| New Session / Open Project | MVP |
| Sidebar + search + filters + archive | MVP |
| Settings (General, Appearance, Terminal, Keybindings, Agents) | MVP mínimo |
| Command Palette y búsqueda en terminal | MVP |
| Agent detail y aprobaciones estructuradas | MVP si el adaptador lo soporta; si no, usar CLI |
| Git changes/diff y worktrees | Siguiente incremento |
| Historial y recuperación de sesiones avanzados | Siguiente incremento |
| Orchestrator / task graph | Posterior |
| SSH, daemon, extensiones, métricas avanzadas | Posterior, fuera de MVP |

No mostrar acciones futuras como si funcionaran. Ocultar o deshabilitar con explicación. No inventar datos de proveedores. Mockups de desarrollo deben estar identificados como fixtures; la aplicación de producción debe mostrar datos reales.

## 5. Flujos y componentes

### 5.1 Welcome y proyectos
Primera apertura: área central con marca discreta, `Open project`, `New terminal`, `New agent session`, y proyectos recientes si existen. Seleccionar directorio mediante diálogo nativo; validar existencia y permisos; no exigir Git, detectar repo local opcionalmente. Sin login obligatorio de RyftCode ni pantalla de bienvenida recurrente. No instalar agentes automáticamente. Mostrar errores de ruta con opción de corregir. Proyecto = directorio local identificado por ID estable; evitar duplicados por rutas equivalentes.

### 5.2 Sidebar
Arriba New session (abre modal), botón de proyecto, buscador y filtros All/Waiting/Working con contadores reales sobre sesiones activas. Grupo por proyecto con expand/collapse. Cada fila: icono proveedor, título editable, estado + breve descripción si disponible, edad/tiempo etiquetado (no confundir tiempo desde actividad con duración), indicador de no leído. Orden por actividad reciente por defecto; selección estable. Click enfoca/abre la vista; menú contextual Rename, Reveal folder, Split, Stop, Archive según estado. No cerrar el proceso al ocultar sidebar. Abajo Archived con contador, Settings y accesos compactos opcionales. No inferir actividad del modelo por animación del terminal.

### 5.3 New Session
Modal compacto ancho 480–560: proyecto/directorio (obligatorio), tipo Shell/Agent, proveedor/perfil, shell o ejecutable detectado, nombre opcional. Para agente, modelo/perfil y permisos solo si el proveedor los admite; opción de worktree cuando esté implementada. Comando efectivo visible de forma segura (ocultar secretos). Validar con mensaje inline; Create deshabilitado si inválido. Arrancar con perfil de permisos conservador. Si falta CLI, mostrar instalación/documentación oficial; nunca instalar, autenticar o elevar privilegios sin acción explícita. Esc cancela. Enter confirma si válido y foco no requiere otra acción. Fallo de spawn crea estado Failed recuperable, no una sesión fantasma Running.

### 5.4 Tabs y splits
Barra horizontal desplazable si desborda, icono y título truncado, estado discreto, cerrar y añadir. Reordenar, seleccionar, mover entre grupos (si soportado), menú Split Right / Split Down / Close Pane / Rename / Maximize Pane. Cada pane tiene foco visible con borde tenue naranja sin alterar ANSI; separador arrastrable; calcular filas/columnas y notificar resize real al PTY de la hoja correspondiente. Cerrar vista no equivale a detener proceso: si última vista con proceso vivo, presentar opciones mantener en la sesión activa de la app, detener y cerrar, cancelar; mantener solo mientras host siga vivo si no hay daemon. Cerrar pestaña no mata sesiones ocultas sin confirmación. Atajos no deben interceptar entradas normales de TUI.

### 5.5 Terminal PTY
El contenido visible debe provenir del grid real del emulador, con colores ANSI/truecolor, cursor, scrollback acotado, alternate screen, selección, copy/paste, IME, Unicode, fuentes de fallback y modos mouse/bracketed paste cuando corresponda. Implementar búsqueda en scrollback y navegación de coincidencias; scroll manual desactiva seguimiento automático y aparece Jump to bottom. No usar una caja de texto externa fija para imitar el prompt del CLI. Entrada, cursor, statusline y diffs de Codex/Claude en PTY son propiedad de la aplicación hija. No convertir secuencias ANSI a HTML ni reinterpretar texto como comandos. Renderizar terminal y chrome por separado. Copiar selección explícita; pegar texto multilínea con aviso cuando proceda, no enviar Enter adicional. Controlar OSC (especialmente clipboard/links), abrir URLs por acción explícita, no ejecutar acciones externas desde salida no confiable. Ctrl+C se envía al PTY salvo acción explícita de copiar; distinguir señales y kill. No bloquear UI por lecturas PTY; preservar orden de bytes.

### 5.6 Vista estructurada de agente (cuando hay protocolo)
Diferente al modo PTY: timeline de mensajes, herramientas, cambios, solicitudes y resultados originados en eventos reales; composer al pie para enviar prompt al adaptador; botones Stop/Cancel según capacidades. Mostrar origen de estado/métricas. Tool calls colapsables, salida larga limitada con expansión; diffs accesibles y seleccionables. Solicitudes de aprobación: descripción, comando/archivo, alcance, proveedor y acciones Allow once/Deny u otras realmente soportadas; sin autoaceptar, sin fingir aprobación en PTY. Alertas con notificación opcional y sin contenido sensible por defecto. Nunca arrancar a la vez CLI y protocolo para la misma tarea sin intención explícita del usuario.

### 5.7 Agent detail y estados
Panel opcional no intrusivo: nombre, proyecto, modo, proveedor, modelo si conocido, directorio, estado, hora inicio, última actividad, permisos efectivos conocidos, uso si reportado. Modelo `Idle, Starting, Running, WaitingForInput, WaitingForApproval, Completed, Failed, Cancelled, Disconnected, Unknown`; Thinking solo con evento fiable. En PTY puro distinguir Process running/exited de estado de tarea desconocido. Completed/Failed por tarea solo con señal fiable; exit code 0 significa proceso terminó correctamente, no necesariamente objetivo cumplido. Waiting/Working filtros no inventan estados. N/A si no se conoce métrica. No presentar cuota semanal de suscripción sin API autorizada. Stop, interrupt y force kill son acciones diferentes, con confirmación para kill y procesos activos cuando aplique.

### 5.8 Archive e historial
Archivados fuera de la lista activa; no archivar proceso vivo sin decisión explícita sobre su terminación o mantenerlo activo. Lista con proyecto, título, proveedor, fecha, estado final, búsqueda y menú Restore/Delete. Restore recupera metadatos/vista o reanuda mediante ID de sesión del proveedor si existe; no equivale a resucitar un PTY. Eliminar historial requiere confirmación; no borrar proyecto ni worktree. Persistir metadatos/layout por defecto; transcripciones opcionales con retención, almacenamiento protegido y exclusiones de secretos best effort. No prometer redacción perfecta. Tras reinicio marcar procesos no reconectables como Interrupted/Disconnected y ofrecer nueva sesión; no reproducir comandos automáticamente.

### 5.9 Settings
Ventana o panel propio con navegación izquierda: General (inicio, idioma, restauración), Appearance (tema, tamaño UI, densidad, movimiento), Terminal (font, size, scrollback, shell, cursor, copy/paste), Agents (detectar CLI, perfiles, capacidades, auth externa), Keybindings (búsqueda, conflictos, reset), Privacy & Security (retención, logs, permisos, telemetría propia apagada), About (versión, licencias, diagnóstico). Git settings al incorporar Git; no mostrar credenciales en texto plano. Aplicar cambios visuales inmediatamente cuando seguro; para cambios que requieren reinicio, indicar y confirmar. Guardar settings atómicamente con defaults válidos; reset por sección. No incluir archivos de fuentes en entregas de chat; si se empaquetan en la aplicación conservar licencias y avisos.

### 5.10 Command palette y shortcuts
Paleta con búsqueda fuzzy, teclado, categoría, descripción y atajo; invocar la misma acción que menú/botón; sólo comandos habilitados. Propuesta Windows/Linux: Ctrl+Shift+P palette, Ctrl+Shift+T nueva sesión, Ctrl+Shift+F buscar terminal, Ctrl+Shift+C/V copiar/pegar, Ctrl+Tab/Ctrl+Shift+Tab pestañas, Ctrl+Shift+E toggle sidebar (ajustable); macOS adaptar Cmd. Split y close asignables; no interferir Ctrl+C, Ctrl+Z, Ctrl+D o aplicaciones TUI; resolver conflictos por contexto; respetar IME. Documentar combinaciones en tooltips. Esc cierra modal/palette solo si tienen foco; de otro modo pasa a PTY.

### 5.11 Statusbar
Global: número de sesiones activas reales, proyecto/branch seleccionado si disponible, estado local y versión opcional. Por pane: proveedor/modo/estado y tiempo real solo si aportan valor y no duplican statusline del CLI. En PTY no añadir métricas ficticias ni reproducir artificialmente el prompt de la captura. Foco y conexión deben ser identificables sin color. Reducir contenido al faltar espacio, tooltip para información completa.

### 5.12 Git y orquestación (posteriores)
Vista Changes con lista de archivos, diff unificado/lado a lado, signos +/-, estados staged/unstaged y worktree activo; no aplicar/deshacer/merge sin acción explícita. Worktree por tarea, seleccionar base y advertir cambios pendientes; aislamiento de conflictos, no sandbox. Orchestrator: lista o grafo de tareas con dependencias, roles, adaptador, progreso real, pausa/cancelación cuando soportado, aprobaciones y revisión antes de integración. No presentar resultados simulados en producción. Limitar concurrencia configurable y no iniciar gastos de API ocultos.

## 6. Interacciones y accesibilidad

- Navegación completa de chrome con teclado, foco visible, retorno de foco tras modal; etiquetas accesibles, roles y anuncios de estados cuando API de GPUI/plataforma lo permita. Validar con Narrator en Windows y documentar brechas del framework.
- Contraste WCAG AA como referencia, texto 4.5:1 cuando corresponde; no depender del color. Texto oscuro sobre naranja; no usar acento en toda la UI. Reducción de movimiento. No aplicar blur o glow a texto.
- Tooltip para iconos ambiguos y títulos truncados, sin impedir interacción; hover, pressed, disabled, selected, focus y error explícitos. Loading sin bloquear otras sesiones; no mostrar spinners que implican trabajo inexistente.
- Validar layout al cambiar DPI/monitor y tamaño. Sidebar colapsable; pestañas con overflow; no truncar controles esenciales. Probar terminal a distintas fuentes, caracteres CJK, combinantes, emoji, box drawing, Powerline, cursor y selección. Ajustar altura de celda a métricas reales; fallback no debe desalinear grid.
- Notificaciones locales opt-in por sesión o tipo; no notificar cada fragmento de salida; sin secretos en notificaciones. Ningún auto-approval por defecto.

## 7. Componentes y límites de implementación

`AppShell`, `Titlebar`, `TabStrip`, `ProjectSidebar`, `SessionRow`, `SessionFilters`, `PaneTree`, `TerminalView`, `AgentTimeline`, `Statusbar`, `NewSessionDialog`, `CommandPalette`, `SettingsView`, `ArchiveView`, `ApprovalDialog`, `Toast`, `Theme`, `Keymap`. UI consume modelos de estado y eventos; no ejecutar shell ni SQL desde componentes; no hacer I/O bloqueante en el hilo de UI; suscripciones y tareas cancelables. Separar SessionId/PaneId/TabId/ProjectId. Mantener tokens centralizados, traducciones por claves, acciones tipadas y capabilities declaradas. El renderer GPUI debe ser prototipado antes de asumir viabilidad: abrir ventana, dibujar grid, teclado/IME, resize, seleccionar texto y prueba con CLI real. Si falla, registrar decisión de arquitectura; no introducir WGPU paralelo ni WebView por iniciativa silenciosa.

## 8. Criterios de aceptación y tareas UI

- [ ] Ventana nativa Windows inicia y muestra welcome real; sin WebView. Evidencia screenshot 1440×900 y tamaño mínimo.
- [ ] Tema y fuentes centralizados; fuente fallback funciona y ninguna fuente ausente bloquea arranque. Capturas DPI 100/150/200 %.
- [ ] Crear proyecto local y abrir PowerShell real con PTY; comando y salida ANSI verificables; resize correcto.
- [ ] Dos terminales independientes en split, foco y teclado independientes; ejecutar comandos distintos y comprobar que no se cruzan.
- [ ] Alternar tabs, colapsar sidebar y maximizar panel sin perder proceso ni layout; probar cierre con sesión activa.
- [ ] New Session valida ruta y ejecutable; detecta CLI faltante y presenta recuperación; no simula estado Running.
- [ ] Sidebar agrupa y filtra estados observables; para PTY sin telemetría de agente indica desconocido/estado de proceso.
- [ ] Search en sidebar y terminal, copy/paste, scrollback y jump to bottom; probar Ctrl+C e IME.
- [ ] Probar al menos un CLI de agente instalado en PTY real (p. ej. Codex), sin inventar eventos ni aprobar acciones en su nombre. Si no hay auth/CLI, documentar bloqueo y probar shell, no afirmar integración exitosa.
- [ ] Settings guarda tema, fuente y keybindings; restauración de layout sin ejecutar comandos automáticamente.
- [ ] Archive/restore conserva metadatos; restart marca sesiones sin reconexión como interrumpidas; no elimina repos.
- [ ] Permisos y confirmaciones, manejo seguro de OSC/clipboard, eliminación y logs revisados.
- [ ] Pruebas de contraste, teclado, DPI, Unicode y reporte de accesibilidad de framework; screenshots y resultados reales, no solo mocks.
- [ ] Medir UI en reposo y con 1/4/8 terminales, scroll de salida abundante, resize y carga prolongada; separar RAM/CPU de la app y procesos hijos. Objetivos de rendimiento previos no son garantías; registrar hardware, versiones y metodología.

## 9. Orden de ejecución UI para Codex (no es aún prompt maestro)

1. Spike Windows GPUI + terminal real con grid y fuente Azeret Mono; criterios mínimos de teclado, resize y renderizado.
2. AppShell + theme + keymap + welcome. Componentes compartidos, sin funcionalidades falsas.
3. TerminalView y lifecycle de sesiones; tabs, pane tree y split resize.
4. Proyectos, sidebar, filtros, modal New Session y adaptador PTY inicial.
5. Settings, command palette, archive, persistencia y estados de error.
6. Vista estructurada y aprobaciones solo con adaptador real; después Git y orquestación.
7. Validación visual/funcional, seguridad, benchmarks y documentación. La siguiente fase definirá arquitectura técnica, contratos, dependencias y plan maestro de tareas.

## 10. Decisiones pendientes

Validar GPUI en Windows antes de comprometer implementación; decidir librería PTY y alcance exacto de adaptadores en fase técnica; comprobar Azeret Mono con grid real y símbolos; cerrar icono vectorial y verificar nombre comercial; daemon posterior o cierre explícito en MVP. No asumir que una captura prueba el funcionamiento interno del producto de referencia.

## 11. Refinamiento G2-UI

R3 coloca el centro del conjunto de Home al 48 % de la altura disponible y reduce primero el wordmark cuando disminuye el alto. La fila del compositor usa controles de 32 px. La barra de pestañas ocupa 34 px debajo del marco nativo de Windows. Los nombres de sesiones detenidas se atenúan en la sidebar, conservando selección y estados de error. [Refinamiento R3](reports/G2-UI-R3-REFINEMENT.md).

La iteración R2 usa un wordmark vectorial angular en #191919 sobre #0A0A0A. El campo de nombre ocupa la fila superior del compositor. La fila inferior contiene acciones, tipo, proveedor, perfil y lanzamiento. El proyecto se selecciona debajo. Con poco espacio, tipo y perfil pasan a **+**. La pestaña de inicio se denomina **New session** y el fondo seleccionado es #303030. [Especificación y evidencia R2](reports/G2-UI-R2-REFINEMENT.md).

El Home usa un launcher compacto con nombre, proyecto, proveedor, perfil y destino. El proyecto aporta el directorio de trabajo. Custom CLI conserva la edición avanzada del directorio y el ejecutable. La pestaña Home identifica la vista actual. El chrome de Windows conserva sus controles de sistema. La sidebar ubica proyectos y sesiones arriba y mantiene la actividad a partir del estado del proceso. Las preferencias editables conservan sus contratos de almacenamiento. [Validación G2-UI](reports/G2-UI-REFINEMENT.md).
