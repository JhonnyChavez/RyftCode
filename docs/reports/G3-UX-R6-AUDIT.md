# G3-UX-R6.0 — Auditoría de producto

**G3 PENDING · Propuesta R6 pendiente de aprobación del propietario.** Auditoría del árbol de trabajo sobre `a458f77199730c0ccc625ab34f6de7c4e3b150f2`, incluidas las correcciones locales de estabilización. Los estados describen lo que existe en el repositorio. Las pruebas históricas proceden del candidato `7C5F3F0D043A4E8FDC7D9531CC4D1B5EDACECC5F204DC4CF0B9C59B7617E526C`. [Estabilización y capturas](G3-TARGETED-STABILIZATION.md)

| Superficie | Estado | Evidencia y diferencia que aborda R6 |
|---|---|---|
| Shell, pestañas y paneles | Implementado · variante parcial | Menú de seis grupos, pestañas, focus/splits, Win32 predeterminado. La franja unificada sigue experimental. Conviene unificar la visibilidad de acciones y probar teclado y recuperación del foco. [R5](G3-UI-R5-NATIVE-SHELL.md) |
| Home y Nueva sesión | Implementado · selectores parciales | Wordmark original, modalidades, proyecto, perfiles y lanzamiento explícito. Conservar composición. Ordenar agente, modo y modelo por capacidad y espacio disponible. |
| Hub | Implementado · gestión parcial | Proyectos, búsqueda por título, recientes y Archive. Reutilizar operaciones de proyectos y sesiones. La agrupación y los filtros por estado necesitan presentación coherente. Archivo y restauración dependen del tipo de registro. Desvincular elimina metadatos y memorias de ese proyecto/módulos, con confirmación, y conserva carpeta, archivos y procesos. |
| Conversación | Parcial | Timeline, streaming, Markdown nativo acotado, Cancel y permisos/eventos estructurados. Hoy se muestra una llamada reciente. Faltan tarjetas expandibles, copia dedicada de bloques, atribución verificable de archivos y aceptación real ACP. |
| Files y Code Viewer | Implementado · pendientes visuales | Carga acotada, búsqueda, sintaxis, numeración fija y lista virtualizada. Se verificaron 3, 100 y 10.000 líneas y copia Unicode en estabilización. Árbol y código simultáneos, y wrap medido, quedan pendientes. |
| Changes y Diff | Implementado · cobertura parcial | Staged y unstaged preservan grupo+ruta. Unificado/paralelo, hunk anterior/siguiente, contexto, scroll y advertencia real. Los botones textuales siguen ocupando ancho. El lector no cubre con exhaustividad binarios, transformaciones y casos acotados. |
| Terminal y Mixed Workspace | Implementado · presets parciales | Job Objects, sesiones independientes, split reajustable, ratio 70/30 de revisión y restauración sin hijos observada. Diseñar el dock sobre el árbol existente. Los presets completos requieren verificar identidad y foco bajo cada transición. |
| Settings y preferencias | Parcial | Cascada y formularios de sidebar/terminal. Hay persistencia TOML acotada y un toggle local de notificaciones. Falta destino navegable y búsqueda de preferencias. [Matriz](G3-UX-R6-SETTINGS-MATRIX.md) |
| Command Palette | Parcial | Paleta y `Workspace::run_command` existen. Categorías, etiquetas y atajos se distribuyen entre tabla, menú y vista. La consolidación debe cubrir los comandos repetidos y preservar atajos PTY. |
| Agents y Providers | Parcial | Detección local de ejecutables y perfiles, modalidad CLI separada de ACP. Catálogo remoto, favoritos y autenticación administrada requieren contratos y evidencia. |
| Memory | Implementado · presentación parcial | CRUD, filtro, activación, ámbitos y CAS sobre SQLite. La UI aparece sobre el workspace. Proponer destino dedicado reutilizando sus servicios. |
| Context Inspector, MCP y Skills | Parcial o pendiente | Conversation ya presenta algunos estados y métricas desconocidas como N/A. Inspector dedicado y datos de uso reales pendientes. MCP requiere alcance autorizado. Gestor Skills en G4-I10 por ADR 0008. |

## Inventario de controles GPUI

| Contratos R6 | Punto de partida | Trabajo después de la aprobación |
|---|---|---|
| Button, IconButton, Tooltip, Badge | `native/theme.rs`, `workspace/view.rs`, estados del core | Reusar botones y recursos. Añadir variante semántica, foco visible y etiqueta accesible; comprobar UIA. |
| Dropdown, Select, Combobox, SearchInput, Popover | `view/home.rs`, `native/form.rs`, `shell_menu.rs` | Aplicar un contrato de abrir/seleccionar/cancelar y foco. Reusar entrada IME y etiquetar buscadores. |
| Checkbox, Switch, Slider, SegmentedControl | Toggle de notificaciones y selectores inline | Construir variantes cuando tengan un consumidor. Probar teclado y tipo de valor. |
| ContextMenu, CommandPalette, Dialog | `shell_menu.rs`, `view/components.rs`, formulario, fallback Win32 | Unificar comando y habilitación. Mantener diálogo Win32 para cierre mientras se valida su alternativa. |
| Tabs, Sidebar, Toolbar, StatusBar | `workspace/view.rs`, `workspace.rs` | Prioridad de acciones por vista, overflow y foco de regreso. |
| SplitPane, TreeView, ScrollArea | `view/tree.rs`, `workspace/review.rs`, `uniform_list` | Reusar divisores y listas virtualizadas; acotar medidas por viewport. |
| SettingsRow, EmptyState, LoadingState, ErrorState, Toast | Filas ad hoc, `issue`, `process_notice`, estados de carga | Unificar presentación donde se repita. Mantener errores junto a la acción con reintento explícito si procede. |

## Referencias y decisiones

| Vistas revisadas | Aplicación a RyftCode |
|---|---|
| OpenCode 01–02 y capturas locales de Hub/Nueva sesión | Un destino de gestión de proyectos y un compositor centrado. La lista de sesiones vive en Hub y pestañas; Nueva sesión conserva el wordmark original. |
| 03–08 y la captura del menú R5 | Mantener grupos de menú y atajos visibles. Menú, paleta y barra comparten identificadores y disponibilidad. |
| 09–12 y 16 | Selectores filtrables para capacidades negociadas. Detección de ejecutable, autenticación y modelo son datos distintos. |
| 13–15 y 17–19, capturas de revisión y Mixed | Separar árbol y documento, ofrecer barra compacta y conservar un terminal inferior independiente. |
| 20 y capturas de Memory | Inspector dedicado con procedencia y N/A. Edición explícita de memoria local, visible por ámbito. |
| Captura inicial de Midudev | Conservar densidad moderada, sesiones paralelas y foco claro. Mantener controles de ventana Windows. |

Se inspeccionaron visualmente los 20 originales, la captura inicial de Midudev, los tres PNG del propietario descritos en R5 y un conjunto de capturas reales de la validación local. Los originales son privados y las hojas de contacto quedaron bajo `target/`. [Índice privado](../reference/opencode-2026-12-14/README.md) · [R4](G3-UI-R4-VISUAL-FIDELITY.md) · [R5](G3-UI-R5-NATIVE-SHELL.md)

- OpenCode aporta organización de sesiones y separación entre agente, modelo, proveedor, herramientas y permisos. Se consultaron producto, documentación pública y repositorio. Los contratos de una versión instalada se verificarán en la integración real. [Producto](https://opencode.ai/) · [Documentación](https://opencode.ai/docs/) · [Repositorio](https://github.com/anomalyco/opencode)
- Zed aporta acciones por teclado, acceso a proyectos y navegación al espacio de trabajo. Su revisión editable inspira la agrupación visual de RyftCode, que ofrece operaciones Git de lectura en G3. [Producto](https://zed.dev/) · [Documentación](https://zed.dev/docs/)
- Skills.sh aporta descubrimiento público. La gestión, procedencia, compatibilidad y consentimiento se rigen por G4-I10. [Directorio](https://www.skills.sh/) · [ADR 0008](../adr/0008-skills-interoperability.md)

## Veredicto

R6.0 entrega la auditoría, propuestas y criterios de validación. R6.1–R6.7 siguen pendientes de aprobación de diseño. La aceptación técnica de G3 mantiene la secuencia de OpenCode ACP y Codex App Server y requiere su evidencia real. SEC-G1-001 sigue OPEN. [Plan y propuestas](G3-UX-R6-IMPLEMENTATION.md) · [ADR 0005](../adr/0005-g3-conditioned-transition.md) · [SEC-G1-001](SEC-G1-001-INCIDENT-REPORT.md)
