# G3-UI-R4 — Fidelidad visual y shell nativo

**14 de diciembre de 2026 · PENDING.** Refinamiento transversal de G3-UI-01 a G3-UI-12. Las referencias documentan el diseño observado. La aceptación se realiza sobre una ventana RyftCode real y requiere revisión del propietario.

## Auditoría de las referencias

Las proporciones son estimaciones sobre cada imagen. Los comportamientos descritos se limitan a lo visible, como selección, disposición y controles ofrecidos. La última columna indica las correcciones de RyftCode y la evidencia que falta obtener. Las referencias se conservan en el repositorio local. [Índice de las 20 referencias](../reference/opencode-2026-12-14/README.md).

| Ref. y pantalla | Composición observada | Jerarquía y comportamiento visible | RyftCode antes de R4 | Corrección y evidencia requerida |
|---|---|---|---|---|
| 01 Hub | Superficie compartida. Proyectos ~¼ a la izquierda, recientes ~¾ a la derecha. Búsqueda arriba y gestión cerca del pie. | Grafito, divisor fino, listas compactas, selección más clara que el fondo. | Listados funcionales con regiones visualmente separadas. | Superficie única y acciones Settings/Help. Capturar con varios proyectos, recientes y búsqueda. |
| 02 Nueva sesión | Wordmark centrado encima de un compositor de ancho semejante. El proyecto queda centrado debajo. | Contraste bajo en la marca, sombra de fondo mínima, acción primaria al extremo derecho. | Centro geométrico y opciones reales, con etiqueta de entorno redundante. | Conservar marca RyftCode y retirar etiqueta. Medir ancho, separación, posición y overflow. |
| 03 File | Lista vertical bajo el extremo superior izquierdo y comandos a su derecha, alineados con File. | Dos superficies oscuras, hover gris, atajos al extremo derecho. Aparecen acciones de sesión, archivos y ventana. | Grupos disponibles en una barra dentro del menú. | Cascada anclada y comandos existentes. Capturar el submenú y comprobar Escape y restauración de foco. |
| 04 Edit | Segundo elemento de la lista principal, con edición a su derecha. Anchos según contenido. | Selección gris, texto claro y atajos atenuados, incluida la acción de pegar. | Acciones PTY disponibles según foco. | Misma cascada con habilitación real. Capturar Paste y verificar que Ctrl+C conserva su ruta. |
| 05 View | Tercer grupo, comandos de visibilidad a su derecha, filas y separadores compactos. | Diferencia tonal entre elemento activo e inactivo. Hay acciones de paneles y pantalla. | Navegación lateral y opciones del workspace en grupos planos. | Cascada con vistas reales. Capturar Toggle sidebar y comprobar el estado resultante. |
| 06 Go | Cuarto grupo alineado con un submenú compacto hacia la derecha. | Navegación vertical, distinción por selección y atajos secundarios. | Registro de cambios de pestaña y navegación. | Agrupar destinos disponibles. Capturar y probar anterior/siguiente con más de una pestaña. |
| 07 Window | Quinto grupo y menú breve anclado hacia abajo en la lista. | Controles de ventana agrupados. Atajos discretos y borde oscuro. | Decoración Windows y acciones del registro. | Cascada junto a la barra de aplicación. Capturar y verificar estado Win32, incluido Snap Layouts. |
| 08 Help | Último grupo con destinos de ayuda, adyacente y próximo al pie del menú principal. | Lista de baja densidad con jerarquía plana y acciones de ayuda. | Help existente en el registro. | Destinos reales desde Hub y cascada. Capturar ambos accesos y comprobar destino. |
| 09 Model selector | Selector flotante sobre el control del compositor con búsqueda y lista agrupada. | Texto claro en selección, metadatos secundarios y marca del modelo elegido. | Visualización del modelo que declara el runtime cuando está disponible. | Falta selector de catálogo negociado. Validar con catálogo real y constatar que elegir no envía un prompt. |
| 10 Manage Models | Superficie central más ancha con búsqueda superior, grupos y controles alineados en cada fila. | Jerarquía discreta de título, subtítulos y elementos. Hay gestión de visibilidad y acceso a conexión. | Sin gestor negociado. | Pendiente de contrato de catálogo y visibilidad. Evidencia con datos reales o estado explícito sin catálogo. |
| 11 Connect Provider | Diálogo central con búsqueda y grupos de proveedores en columnas de lectura vertical. | Nombres destacados, iconos compactos y controles agrupados. | Vista de proveedores y detección local. | Catálogo de conexión pendiente. Capturar detección local y distinguirla de autenticación validada. |
| 12 Autorización | Diálogo centrado con descripción, campo de clave vacío y confirmación explícita. | Anillo de foco y relación clara entre campo y acción. | Autenticación delegada al runtime, sin formulario de credenciales. | Pendiente de mecanismo aprobado. Evidencia futura con credenciales ocultas y autorización correspondiente. |
| 13 Coding / Changes | Conversación ~37% a la izquierda, revisión ~63% a la derecha, separación pequeña y tarjetas redondeadas. Compositor al pie. | Títulos, botones y árbol densos, acciones junto al archivo y diff. | Paneles nativos y documentos en splits separados. | 40/60 junto a conversación, 8 px de separación, pestañas Files/Modified files/Open file y lista lateral ocultable en el diff. Capturar con más de un cambio real. |
| 14 Open in | Menú pequeño anclado al extremo derecho de la cabecera de revisión. | Acciones compactas de destino y copia, capas grafito. | Abrir en Explorer y copiar ruta disponibles por separado. | Etiquetado explícito. Falta selector de editores detectados. Capturar Explorer y comprobar la ruta de un proyecto de prueba. |
| 15 File Explorer | Árbol en una columna dentro de revisión y visor adyacente. Filtro superior, indentación por nivel. | Tipografía compacta, filas de carpetas plegables y selección gris. | Explorador y visor como paneles independientes. | Pestaña Files con lectura y árbol plegable. Abrir un archivo en la misma área. La lista ocultable adyacente de esta revisión corresponde a cambios Git. El árbol completo adyacente al visor de archivos queda pendiente. |
| 16 Plan/Build | Selector sobre los controles inferiores de conversación, abierto hacia arriba. | Lista pequeña, estado seleccionado y fondo elevado. | Se muestra el modo declarado por el proveedor cuando lo informa. | Jerarquía más compacta en conversación. Falta selector negociado. Evidencia con modos confirmados por el proveedor. |
| 17 Diff paralelo | Mitades casi iguales, dos calles de línea y controles compactos arriba. | Fondos semánticos para adición/supresión, zonas de contexto y números atenuados. | Parser Git, alineación y opción paralela existentes. | Resaltado por lenguaje y controles más claros. Capturar con reemplazos desiguales y texto largo. |
| 18 Diff unificado | Columna continua en revisión, controles arriba y calles de línea compactas. | Distinción por fondo y signo, contexto con menor énfasis. | Diff unificado, números y navegación de hunks. | Añadir resaltado de lenguaje sin perder marca de cambio. Capturar ambos modos sobre el mismo diff. |
| 19 Todas las líneas | Contexto desde el inicio del archivo y controles de expansión en la cabecera. | Filas de contexto más neutras que las modificaciones, numeración continua. | Contexto completo opcional a partir de Git. | Etiquetas Show all lines y Fold unchanged. Capturar inicio/fin y verificar contra el fixture. |
| 20 Context Inspector | Pestaña de revisión con métricas y metadatos en dos columnas, exportación al pie. | Ocupación y consumo acumulado aparecen como datos distintos. | Sin inspector visual con datos estructurados suficientes. | Pendiente de eventos/capacidades. Validar con fuente real y sin inferir ocupación a partir de tokens acumulados. |

## Cambios integrados

- `view.rs`, `shell_menu.rs` y `theme.rs` disponen una franja de aplicación de **40 px lógicos**, de ancho completo, sobre la navegación lateral. El menú ancla a su borde izquierdo. Los grupos cambian por puntero, clic y teclado. Los controles usan #242424 y #343434.
- `view/home.rs` usa una única superficie #171717 para el Hub. El compositor conserva el canvas #0A0A0A, wordmark #191919, ancho objetivo de 720–900 px que se reduce al espacio disponible, altura de 110 o 122 px y radio de 12 px. La separación se adapta entre 16 y 46 px para pantallas estrechas y DPI altos. Se conserva la preferencia lateral del workspace.
- `workspace.rs`, `review.rs` y `conversation.rs` abren Changes a la derecha de una conversación activa con reparto inicial **40/60** y divisor de **8 px** para ese par. Los paneles usan radio de **8 px**. El compositor queda debajo del área desplazable. Files, Modified files y Open file cambian la vista del panel mediante las fuentes de datos existentes. La vista actual usa el contrato de persistencia anterior. La última pestaña Open file queda en memoria mientras ese panel existe. Una carga sustituida se cancela y sus resultados quedan ligados a la petición original.
- `review/document.rs` aplica el resaltado de lenguaje a filas de diff, preservando el fondo semántico, las líneas reales y los números. Al entrar desde Modified files, el diff permite recorrer archivos según el orden del listado y mostrar u ocultar una columna de cambios de 180 px desde 520 px de ancho disponible. En paneles menores, el diff utiliza todo el ancho. Terminal below reutiliza el formulario y split existentes para colocar una terminal debajo del panel de revisión tras el lanzamiento explícito. Quedan pendientes el dock de ancho completo, el árbol del proyecto junto al visor de archivos y Context.

### Decoración Windows

GPUI 0.2.2 admite controles de ventana renderizados por el cliente. Su despachador Win32 convierte áreas de arrastre, cierre, maximización y minimización en `HTCAPTION`, `HTCLOSE`, `HTMAXBUTTON` y `HTMINBUTTON` desde `WM_NCHITTEST`. El soporte de esa API deja por comprobar el comportamiento físico de Snap Layouts, menú del sistema, DPI, accesibilidad y bordes. Se conserva `TitlebarOptions` con decoración del sistema y una franja interior de 40 px. El resultado visible sigue teniendo la banda nativa y la franja de aplicación. [Configuración de la ventana](../../crates/ryftcode-app/src/native/mod.rs).

## Aceptación visual

Las resoluciones son el área de prueba en píxeles físicos. Para cada combinación, registrar viewport lógico, escala, tamaño de pantalla, resolución del cliente, captura y acciones de foco. La geometría calculada por una prueba Rust se registra por separado. **BLOCKED** indica ausencia de una corrida visual autorizada para el nuevo SHA-256.

| Resolución | 100% | 125% | 150% | 200% |
|---|---|---|---|---|
| 1280×720 | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| 1440×900 | BLOCKED | BLOCKED | BLOCKED | BLOCKED |
| 1920×1080 | BLOCKED | BLOCKED | BLOCKED | BLOCKED |

En cada celda comprobar centrado, legibilidad, clipping, hit targets, límites del scroll y transición Hub ↔ Nueva sesión. En Coding arrastrar el divisor, cambiar archivos y modos, alternar pestañas y comprobar foco entre terminal y conversación. En Windows probar arrastre nativo, resize por esquinas, minimizar, restaurar, Snap Layouts, Alt+Space, Alt+F4, teclado, IME y portapapeles. Conservar la comparación lado a lado en `docs/reports/evidence/g3-ui-r4/` cuando se habilite la corrida. Identificar el fixture y conservar rutas y credenciales fuera de las imágenes.

## Pruebas e identidad

La baseline histórica es de 106 pruebas ordinarias y cuatro optativas. El binario histórico se conserva en `target/g3-ui-integration/release-build/x86_64-pc-windows-msvc/release/ryftcode.exe` con SHA-256 `B7458CE2C0DDB02551F24FFA07866EB5CD75E05094C4D5715F2F974F04B0808C`. La corrida actual se registra por separado. [Informe y evidencia de la baseline](G3-UI-UX-INTEGRATION.md).

| Comprobación en Windows x64 | Resultado | Evidencia local |
|---|---|---|
| `cargo fmt --all -- --check` | PASS · 0 | [Salida](../../target/g3-ui-r4/fmt-final.log) |
| Check de workspace, todos los targets, lockfile y offline | PASS · 0 | [Salida](../../target/g3-ui-r4/check-final.log) |
| Clippy de workspace con `-D warnings` | PASS · 0 | [Salida](../../target/g3-ui-r4/clippy-final.log) |
| Suite de workspace, ejecución serial | PASS · 107 pruebas, 0 fallos. Incluye distinción de la misma ruta preparada y sin preparar al navegar entre cambios. | [Salida](../../target/g3-ui-r4/tests-final.log) |
| Dos fixtures VT nativos | PASS · bracketed paste, ratón SGR e interrupciones consecutivas de un compositor de prueba | [Salida](../../target/g3-ui-r4/vt-final.log) |
| PowerShell 7 por ConPTY | PASS · ida y vuelta | [Salida](../../target/g3-ui-r4/pwsh-final.log) |
| 20 sesiones simultáneas por ConPTY | PASS · listas a 1.26 s, eco a 1.30 s, salida a 1.46 s desde inicio del test | [Salida](../../target/g3-ui-r4/conpty20-final.log) |
| `cargo audit` offline | PASS · 0, 11 avisos de mantenimiento observados | [Salida](../../target/g3-ui-r4/audit-final.log) |
| `cargo deny --locked --offline check` | PASS · 0 | [Salida](../../target/g3-ui-r4/deny-final.log) |
| Release offline x86_64-pc-windows-msvc con lockfile | PASS · 0 | [Salida](../../target/g3-ui-r4/build-final.log) · [Comando y código](../../target/g3-ui-r4/build-final-exit.txt) |
| Examen personalizado de Defender, protección en tiempo real antes y después | PASS · 0, sin amenazas detectadas en el archivo. SHA-256 idéntico antes y después. | [Examen](../../target/g3-ui-r4/defender-scan.log) · [Estado inicial](../../target/g3-ui-r4/defender-before-build.json) · [Estado final y eventos](../../target/g3-ui-r4/defender-after-build.json) |
| Ventana GPUI, foco físico, IME, DPI y validación lado a lado | BLOCKED | Nuevo candidato sin corrida autorizada |
| OpenCode autenticado | BLOCKED | Validación externa regida por ADR 0005 y SEC-G1-001 |

Los cuatro fixtures optativos acreditan el backend ConPTY. La prueba relacionada con las resoluciones comprueba geometría calculada. `proc-macro-error2` 2.0.1 también genera aviso de futura incompatibilidad del compilador. [Comandos y códigos](../../target/g3-ui-r4/checks-final.txt) · [Toolchain](../../target/g3-ui-r4/toolchain.txt).

### Candidato Windows x64

- Archivo de **20 096 512 bytes** en `E:\TRABAJOS DEVS\RYFTCODE\target\g3-ui-r4\release-build\x86_64-pc-windows-msvc\release\ryftcode.exe`.
- SHA-256 `4930A22A5B72B892F415EAC6C2EBB5F9DD421C823E473753421C6CB3AB4F2E8E`. PE32+ de subsistema Windows GUI y Authenticode `NotSigned`. [Identidad](../../target/g3-ui-r4/release-identity.json) · [Cabeceras e imports](../../target/g3-ui-r4/pe-headers-imports.log).
- Rust y Cargo 1.100.1. SHA-256 de Cargo.lock `EEDD7303771F3691AAADE63CAF113077CD3B6E750370A4C629722C65BEA85E06`, igual al de la baseline. Manifiesto local de 129 entradas verificadas, SHA-256 `3BC0E04A6DFFD944C4CD4F61209ED2DA200AD49A58037BBA0790AF9AE634CB44`. Se usó el manifiesto para identificar las fuentes porque el repositorio local carece de HEAD. [Manifiesto](../../target/g3-ui-r4/FINAL-SOURCE-MANIFEST.csv).
- El examen y la compilación corresponden al equipo habitual. Quedan pendientes el contraste independiente, la habilitación del hash para ejecución y las capturas reales.

El incidente **SEC-G1-001 permanece OPEN**. La ejecución gráfica y el proveedor autenticado siguen condicionados al procedimiento vigente. [Incidente](SEC-G1-001-INCIDENT-REPORT.md) · [ADR 0005](../adr/0005-g3-conditioned-transition.md).
