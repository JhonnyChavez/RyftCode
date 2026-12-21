# G3-UX-R6 — Propuestas y entregas

La barra superior reúne menú, Hub, pestañas, Nueva sesión y acciones del contexto activo. Settings vive en una vista de trabajo y vuelve a la pestaña previa al cerrarse. La propuesta conserva el orden de pestañas, las identidades de sesiones y la decoración Win32 predeterminada. [Especificación r1.2 propuesta](../RYFTCODE-UI-UX-MASTER-SPEC.md#g3-ux-r6)

## Propuestas visuales

| Propuesta conceptual | Decisión para revisar |
|---|---|
| [Nueva sesión](evidence/g3-ux-r6/concepts/01-new-session.png) | Conversación y Terminal como modos visibles. Compositor centrado, proyecto debajo y un acceso a recientes. |
| [Workspace Hub](evidence/g3-ux-r6/concepts/02-workspace-hub.png) | Proyectos a la izquierda y sesiones por estado a la derecha. En ventana estrecha, mostrar proyectos y sesiones en vistas consecutivas. |
| [Revisión](evidence/g3-ux-r6/concepts/03-review.png) | Lista de cambios separada, contador por archivo y grupo, selector visual de modo, iconos con tooltip y terminal inferior. |
| [Settings Center](evidence/g3-ux-r6/concepts/04-settings.png) | Buscador, navegación por categorías, preferencias que ya tienen backend y efecto identificado en cada grupo. |

Los PNG son ilustraciones conceptuales con datos de prueba y etiquetas en español para revisión. La localización efectiva sigue pendiente. La baseline visual histórica y la matriz física tienen su propia evidencia. [Capturas de la aplicación real](G3-TARGETED-STABILIZATION.md) · [Protocolo manual](G3-UX-R6-MANUAL-ACCEPTANCE.md)

## Navegación

```mermaid
flowchart LR
  Shell["Shell / menús / paleta"] --> Home["Nueva sesión"]
  Shell --> Hub["Workspace Hub"]
  Shell --> Settings["Settings Center"]
  Hub --> Archive["Archivo"]
  Hub --> Tab["Pestaña existente"]
  Home -->|"Lanzar explícitamente"| T["Terminal"]
  Home -->|"Enviar explícitamente"| C["Conversación ACP"]
  C --> I["Context Inspector"]
  T --> W["Workspace mixto"]
  C --> W
  Tab --> W
  W --> Review["Files / Changes / Diff"]
  Review -->|"Mostrar u ocultar"| Dock["Terminal inferior"]
  Settings --> Memory["Memory local"]
  Settings --> Agents["Agentes detectados"]
```

La revisión, conversación y terminal conservan foco propio. Las acciones de ventana, menú, toolbar y paleta resuelven un mismo comando, con un único handler. El registro incorpora ID, categoría, título, búsqueda, atajo efectivo, accesorio visual, contexto, disponibilidad y handler. La navegación y la selección se prueban separadas del lanzamiento. Los comandos para conectar proveedor, administrar modelos y mostrar métricas se activan según su contrato real.

## Secuencia

| Entrega | Superficie y frontera | Evidencia de salida |
|---|---|---|
| R6.0 | Auditoría, referencias, mapa, matriz y propuestas. | Archivos verificables y aprobación del propietario para el diseño. |
| R6.1 | Centralizar tokens activos sobre `theme.rs` y `view/components.rs`. Herramientas de foco, iconos y labels compartidos. Registrar licencia antes de añadir iconografía. | Contraste y una prueba por variante reutilizada. Verificar teclado, lector de pantalla y DPI. |
| R6.2 | Shell, Hub y composer de inicio. Reusar `view/home.rs`, registro, proyectos y archivo. | Comparar posición del compositor. Renovar recientes y filtros. Abrir una sesión viva con el mismo PID, desvincular carpeta de prueba y volver a una vista restaurada. |
| R6.3 | Toolbar compacta, filtros locales, navegación de hunks, visor y terminal inferior. | Validar diff largo, varias líneas de contexto, staged/unstaged del mismo archivo, scroll y continuidad de PowerShell. Medir filas si se habilita wrap. |
| R6.4 | Settings como vista dedicada, navegación y buscador. Conectar filas con backend mediante el worker de storage. | Cargar TOML v1 previo, rechazar límites inválidos, confirmar guardado y reset, comprobar foco y conservar sesiones al salir. |
| R6.5 | Timeline, estado, permisos y composer de conversación. Mantener presentación incremental. Agentes, modelos y modos según capacidades. | Fixtures de streaming, cancelación y errores. OpenCode ACP real mediante hito y autorización de ADR 0005. |
| R6.6 | Memory local dedicada y Context Inspector disponible. Referenciar MCP y Skills en sus tareas autorizadas. | CAS, aislamiento y persistencia. N/A para datos desconocidos. Probar que navegar no envía Memory. |
| R6.7 | QA técnica y física en Windows del proyecto, aprobación de UI. | Regresiones, candidato/Defender, matriz 3×4, evidencias y comparación reproducible de rendimiento. El contraste independiente conserva su propio criterio de gate. |

El propietario aprobó las cuatro propuestas como dirección inicial y autorizó R6.1–R6.4. La aceptación visual sigue **PENDING**. R5, Memory y la integración vertical real OpenCode conservan sus prioridades. Codex App Server continúa después de OpenCode según ADR 0005. [Roadmap](../roadmap.md)

## Incremento implementado R6.1–R6.4

| Superficie | Disponible en el candidato | Diferencia o verificación pendiente |
|---|---|---|
| Componentes | IconButton compartido, dos SVG originales para actualizar y copiar, foco visual y tooltip. | GPUI 0.2.2 carece de API de nombre accesible para estos elementos personalizados. UIA, foco físico y activación con teclado requieren comprobación. Los iconos no declaran atajos adicionales. |
| Nueva sesión | Wordmark original y modalidad explícita en el compositor amplio. Selectores compactos en espacios reducidos. Elegir modo conserva draft y no lanza procesos. | Catálogos, razonamiento y capacidades autenticadas conservan sus dependencias. |
| Hub | Búsqueda existente, proyectos y filtros nuevos para terminales activas y restauradas. Recientes incluye conversaciones con metadatos. | El filtro de conversaciones por estado no forma parte de este incremento. |
| Review | Flechas, contador de hunks, selector de presentación, búsqueda donde existe, recarga, copia, panel de cambios, acceso a terminal y acciones secundarias. Aviso visible de cobertura Git parcial. | Contador en tamaños suficientes. Sin cambio en la cobertura de Git ni wrap configurable. Evidencia gráfica pendiente. |
| Settings | Vista dedicada y navegación de las 14 categorías. Búsqueda por nombre y descripción, reaprovechando la entrada de texto nativa. Acciones de sidebar, terminal, notificaciones, Memory y atajos conectadas. | Abrir una edición usa los formularios existentes. El buscador filtra categorías y carece de índice de cada ajuste. Bases parciales y pendientes se identifican sin ofrecer controles ficticios. |
| Proyectos | Archivar como opción inicial del diálogo conserva los ámbitos de Memory, revisiones y la carpeta. El borrado permanente sigue separado en el diálogo y anuncia que elimina las memorias asociadas. | La desvinculación permanente con memorias retenidas requeriría un contrato de identidad y una migración SQLite. La FK de proyecto aplica cascada en la eliminación definitiva. |

La fase mantiene la decoración Win32, la identidad de sesiones y el supervisor existente. Skills conserva ADR 0008. OpenCode sigue el orden de ADR 0005. Se podrá aceptar su flujo real con un candidato y una consulta autorizados.


## Refinamientos del candidato de seguimiento

Conversation conserva el wordmark y usa un placeholder conversacional. La fila inferior distingue OpenCode, modelo y modo. El botón con icono de ajustes lleva a Providers & Models. Se probó el acceso y el regreso al compositor en la ventana real. La selección de modelo y modo queda condicionada a lo que permita un proveedor conectado.

Review muestra el hunk seleccionado desde la carga y actualiza la posición al usar anterior y siguiente. El modo visual actual usa un control de alternancia. Conservar el bloque seleccionado al cambiar de modo y seguir el bloque visible al hacer scroll siguen pendientes. El aviso de cobertura parcial permanece visible con la lista abierta. Los iconos no tienen nombres en el árbol UIA de esta versión, aunque se observaron tooltips de navegación y acciones.

Context reúne agente, modelo y modo en conversación. Las métricas ausentes se presentan como N/A. La ejecución autenticada sigue sujeta a ADR 0005. Settings conserva entradas informativas para capacidades parciales y pendientes. [Galería, casos y resultados](G3-UX-R6-MANUAL-ACCEPTANCE.md#evidencia-de-seguimiento-r6)
