# G3-UI-R5 — Shell nativo y refinamiento visual

**14 de diciembre de 2026 · PENDING.** Cambios acotados a G3-UI-01/02/03/04. Se conservan el alcance de G3 y el orden de integraciones de ADR 0005.

## Capturas del propietario y procedencia

Se inspeccionaron los tres PNG más recientes de la carpeta de capturas del propietario. La hora es local en Bogotá. Su aspecto y sus fechas son coherentes con la salida de R4, cuyo hash se verificó de nuevo. Los PNG carecen de un registro de ejecutable, PID, SHA-256 y DPI de la ventana. La consulta al historial de creación de procesos devolvió cero eventos 4688 en el intervalo, y no había un proceso RyftCode activo al consultar. Se usan como evidencia visual del problema reportado. La atribución a un candidato exacto queda **sin confirmar**. [Inventario SHA-256 de los PNG](../../target/g3-ui-r5/owner-screenshots.json) · [Consulta de creación de procesos](../../target/g3-ui-r5/owner-capture-process-audit-host.json).

| Captura local | Tamaño en píxeles | Observación | Referencia que permite comparar |
|---|---:|---|---|
| `135952.png` · 13:59:52 | 1782×1095 | Decoración Windows encima de la franja de pestañas. Barra lateral y rail ocupan cerca de un quinto de la imagen y empujan el conjunto central a la derecha. | 02 y franja superior en 01–08 |
| `140000.png` · 14:00:00 | 1767×1087 | File abre en cascada. Los paneles quedan casi pegados al borde, y detrás siguen visibles la navegación y las dos franjas. | 03 directamente, patrón compartido con 04–08 |
| `140011.png` · 14:00:11 | 1801×1092 | Las listas ya comparten superficie. Search sessions aparece como acción de texto debajo de Recent sessions. Los proyectos usan carpetas genéricas. | 01 |

Los 20 originales se mantienen privados. Las referencias 09–20 describen pantallas fuera de las tres capturas locales, por lo que esas comparaciones carecen de una segunda imagen del propietario. Solo se atribuyen diferencias visuales que ambas fuentes muestran. [Índice de originales](../reference/opencode-2026-12-14/README.md) · [Auditoría completa anterior](G3-UI-R4-VISUAL-FIDELITY.md).

| Ref. | Comparación y decisión R5 |
|---|---|
| 01 Hub | La referencia sitúa la búsqueda sobre Recent sessions y da una inicial a cada proyecto. La captura local tiene búsqueda textual y carpetas. R5 integra el campo en la región derecha y añade iniciales con color por ID. |
| 02 Nueva sesión | En la referencia el compositor se centra en el cliente completo. En la captura local el rail y la sidebar reducen el área de diseño. R5 inicia Nueva sesión con ambas ocultas, conservando el wordmark. |
| 03 File | Ambas capturas muestran una cascada izquierda/derecha. R5 aumenta el margen, ajusta la anchura y separa la acción de cierre. |
| 04 Edit | Solo File aparece abierto en el PNG local. Edit conserva las acciones explícitas de clipboard de terminal y sus atajos reales. |
| 05 View | El PNG muestra la geometría de la cascada con File. View conserva acceso a sidebar, archivos y cambios mediante el registro. |
| 06 Go | Sin PNG local con Go abierto. R5 indica Ctrl+Tab y Ctrl+Shift+Tab para cambiar de pestaña cuando existen varias. |
| 07 Window | El PNG local muestra los controles Win32 por encima de la barra GPUI. La barra unificada se implementó como opción para aceptación física y usa el mismo cierre. |
| 08 Help | El PNG local muestra la categoría, sin su submenú desplegado. Se conserva About y los atajos locales. |
| 09 Model selector | La referencia muestra catálogo filtrable. Las capturas locales no muestran ese componente. Depende de negociación y del hito real del proveedor. |
| 10 Manage Models | Solo existe la captura de referencia. Sigue condicionado por IDs de modelo y gestión local verificables. |
| 11 Connect Provider | Solo existe la captura de referencia. La detección local es independiente de autenticación. |
| 12 Provider auth | Solo existe la captura de referencia. El mecanismo aprobado del runtime gobierna autenticación. |
| 13 Coding / Changes | Las fotos locales no muestran Coding. R5 conserva el reparto y el espaciado de R4. |
| 14 Open in | Solo referencia. Explorer y Copy path siguen disponibles dentro del contrato existente. |
| 15 File Explorer | Solo referencia. El árbol del proyecto simultáneo con Code Viewer continúa pendiente. |
| 16 Plan/Build | Solo referencia. Los modos dependen de las capacidades declaradas por el proveedor. |
| 17 Diff paralelo | Solo referencia. Se conserva el render de las dos columnas y la navegación de R4. |
| 18 Diff unificado | Solo referencia. Se conserva Unified con el contenido local de Git. |
| 19 Todas las líneas | Solo referencia. Se conserva la opción de contexto completo. |
| 20 Context Inspector | Solo referencia. La UI depende de métricas estructuradas y conserva sus criterios de privacidad. |

## Cambios implementados

- Una franja de 40 px sitúa menú, cuadrícula del Hub, pestañas, botón de nueva sesión y herramientas contextuales en ese orden. El modo experimental agrega minimizar, maximizar/restaurar y cerrar al extremo derecho. Usa `WindowControlArea` de GPUI y sus códigos Win32. La vía de puntero de GPUI traduce cierre en `WM_CLOSE`. La activación por teclado utiliza el registro de comandos y la confirmación de cierre existente. Se deja margen superior y lateral para resize. En pantalla completa se ocultan los controles de título experimentales.
- La configuración normal conserva la decoración Win32. `RYFTCODE_EXPERIMENTAL_UNIFIED_TITLEBAR=1` selecciona el modo experimental en el proceso autorizado. GPUI 0.2.2 consulta el área no cliente con el hit-test previo del puntero. Primera entrada del ratón, movimiento rápido, Snap Layouts, accesibilidad y cambio de DPI exigen validación física. [Entrada de ventana](../../crates/ryftcode-app/src/native/workspace/view.rs) · [Opción de validación](../../crates/ryftcode-app/src/native/titlebar.rs).
- Nueva sesión y Hub empiezan sin sidebar. Conversation/Coding y Review conservan su propia visibilidad en memoria. Terminal y vistas con dos o más terminales usan la preferencia persistida existente. La transición entre vistas actúa sobre la presentación. Se mantiene accesible una sesión existente desde su pestaña y el Hub. [Navegación](../../crates/ryftcode-app/src/native/workspace.rs).
- El Hub integra un campo nativo de búsqueda en grafito, con alcance por proyecto, icono y placeholder. Conserva la preedición separada del texto confirmado que filtra. Usa una superficie #171717 de radio 9 px y ancho máximo de contenido de 1280 px. En ancho suficiente, proyectos ocupa cerca del 26% y usa filas de 34 px, icono de inicial de 20 px y selección #343434. En espacio estrecho las regiones se apilan. Recientes mezcla terminales y conversaciones mediante timestamps disponibles. Usa fin o creación para terminales, creación para conversaciones y coloca las entradas sin fecha al final. Las filas de terminal disponen de sus acciones contextuales. [Hub y compositor](../../crates/ryftcode-app/src/native/workspace/view/home.rs).
- La detección local puede priorizar Conversation cuando el ejecutable estructurado es compatible y el compositor conserva su estado inicial. El modo o la elección de proyecto por sí solos no realizan una consulta. Send requiere proyecto, capacidad local, disponibilidad de layout y texto confirmado no vacío. Terminal conserva nombre opcional, con PowerShell como nombre predeterminado del shell integrado.
- Se conserva Coding 40/60, separación inicial de 8 px, pestañas de revisión y lista de cambios ocultable. La terminal inferior sigue disponible por lanzamiento explícito. El dock de ancho completo, el árbol del proyecto junto al visor y los catálogos o métricas que requieren negociación mantienen sus criterios.

## Aceptación física pendiente

Estas seis capturas se guardarán en `docs/reports/evidence/g3-ui-r5/` después de habilitar el SHA-256 conforme a SEC-G1-001. Para emparejar evidencia, anotar hash, hora, eje de pantalla, dimensiones del cliente en píxeles y DPI efectivo. Usar proyectos de prueba y conservar datos privados fuera de la captura. Para comparaciones visuales, fijar tamaño de cliente y DPI antes de contrastar una pareja. La aprobación final corresponde al propietario.

| Archivo | Comprobación | Estado |
|---|---|---|
| `01-new-session.webp` | Abrir Nueva sesión desde Terminal con sidebar activa. Comprobar centro y ausencia de rail. Alternar modos, probar prompt vacío e IME y volver a Terminal con la sidebar conservada. | BLOCKED |
| `02-workspace-hub.webp` | Buscar con teclado, pegado e IME. Confirmar que la preedición no modifica resultados, la confirmación filtra, cancelar conserva la consulta y cambiar de proyecto cambia su alcance. Abrir una sesión viva y comprobar el mismo PID. | BLOCKED |
| `03-unified-titlebar.webp` | Abrir el modo optativo en el mismo candidato. Probar arrastre y doble clic, esquinas y borde superior, primer clic, movimiento rápido, Snap Layouts, Alt+Space, Alt+F4, minimizar, maximizar, restaurar, lector de pantalla, teclado y cancelación del diálogo de cierre. | BLOCKED |
| `04-application-menu.webp` | Abrir cascada con mouse y teclado. Verificar el borde, pantallas estrechas, atajos reales, Escape y retorno de foco. Validar Ctrl+C y pegado en el PTY después de cerrarla. | BLOCKED |
| `05-terminal-workspace.webp` | Abrir dos terminales, registrar PIDs, redimensionar, ocultar sidebar y recuperarla. Pasar por Hub/Nueva sesión, volver y comprobar los mismos PIDs y entrada independiente. | BLOCKED |
| `06-coding-workspace.webp` | Con un proyecto de prueba, comprobar proporción, tabs internas, diff, cambios visibles/ocultables y terminal situada debajo. Una prueba con OpenCode autenticado requiere su autorización propia. | BLOCKED |

Repetir la barra unificada y el fallback a 100%, 125%, 150% y 200%, en ventana normal y maximizada. Usar también dos monitores con diferentes escalas si están disponibles. Probar 1280×720, 1440×900 y 1920×1080 como tamaños de cliente objetivo, con geometría medida. En Hub, el editor nativo existente mantiene selección total y edición al final. Las consultas y sustituciones de rango UTF-16 de IME requieren comprobación física.

En una corrida habilitada, registrar el SHA-256 del ejecutable inmediatamente antes de abrir cada modo. Iniciar el fallback con la variable de entorno ausente. Para la comparación, usar `RYFTCODE_EXPERIMENTAL_UNIFIED_TITLEBAR=1` únicamente en el entorno del proceso de la segunda corrida. Si falla cualquier criterio físico, conservar la decoración Win32 predeterminada y documentar la combinación de DPI y pantalla.

## Pruebas e identidad

Baseline histórica R4 de **107 pruebas principales y cuatro optativas**. SHA-256 R4 `4930A22A5B72B892F415EAC6C2EBB5F9DD421C823E473753421C6CB3AB4F2E8E` preservado. [Resultado R4](G3-UI-R4-VISUAL-FIDELITY.md).

| Prueba | Resultado | Evidencia |
|---|---|---|
| Formato, check de todos los targets y Clippy estricto | PASS · salidas 0 | [Comandos y códigos](../../target/g3-ui-r5/checks.txt) |
| Suite serial del workspace | PASS · 112 pruebas, 0 fallos. Incluye cinco regresiones nuevas de opt-in, navegación, filtro de recientes y ancho de la cascada. | [Salida](../../target/g3-ui-r5/tests.log) |
| Fixtures optativos VT | PASS · 2 pruebas. Bracketed paste, ratón SGR e interrupciones consecutivas de un compositor de prueba. | [Salida](../../target/g3-ui-r5/vt.log) |
| PowerShell 7 por ConPTY | PASS · 1 prueba de ida y vuelta | [Salida](../../target/g3-ui-r5/pwsh.log) |
| 20 sesiones simultáneas por ConPTY | PASS · 1 prueba. Listas a 1.28 s, eco a 1.34 s y salida a 1.52 s desde inicio del fixture. | [Salida](../../target/g3-ui-r5/conpty20.log) |
| Cargo audit y Cargo deny offline | PASS · salidas 0. Se conservan 11 avisos de mantenimiento. | [Audit](../../target/g3-ui-r5/audit.log) · [Deny](../../target/g3-ui-r5/deny.log) |
| Release Windows x64 offline con lockfile fijado | PASS · salida 0, 4 min 50 s reportados por Cargo. | [Salida](../../target/g3-ui-r5/build-release.log) · [Comando y código](../../target/g3-ui-r5/build-exit.txt) |
| Examen personalizado Defender | PASS · salida 0, sin amenazas detectadas en este archivo. Protección en tiempo real antes y después. No se observaron eventos 1116/1117 en el intervalo registrado. | [Examen](../../target/g3-ui-r5/defender-scan.log) · [Estado inicial](../../target/g3-ui-r5/defender-before-build.json) · [Estado final y eventos](../../target/g3-ui-r5/defender-after-build.json) |
| Foco, resize, Snaps, accesibilidad, DPI e IME en la ventana | BLOCKED · requieren corrida autorizada | Matriz de seis capturas |

Las pruebas de layout verifican clasificación de vistas, durabilidad de las referencias de panel al consultar la navegación y geometría calculada. Los fixtures ConPTY cubren procesos reales fuera de la ventana GPUI. El aviso de compatibilidad futura de `proc-macro-error2` 2.0.1 permanece. [Versiones del toolchain](../../target/g3-ui-r5/toolchain.txt).

### Candidato verificado

- Ejecutable de 20 102 656 bytes en `E:\TRABAJOS DEVS\RYFTCODE\target\g3-ui-r5\release-build\x86_64-pc-windows-msvc\release\ryftcode.exe`. PE32+ x64 de subsistema Windows GUI. Authenticode `NotSigned`. [Binario](../../target/g3-ui-r5/release-build/x86_64-pc-windows-msvc/release/ryftcode.exe) · [Cabeceras e imports](../../target/g3-ui-r5/pe-headers-imports.log).
- SHA-256 `663DCAFB36526C4B52ECE128E81FBAD3AC599708AF146ED7777A63942B63E89E`. Se comprobó antes y después del examen. [Identidad](../../target/g3-ui-r5/release-identity.json) · [Verificación posterior al examen](../../target/g3-ui-r5/defender-scan.json).
- Inventario local de 133 entradas verificadas después de compilar, SHA-256 `3C90453A7ECC3D51B6E9AB118A36BC004EAA186914FB13F20263CC96428FA3C4`. El repositorio aún carece de HEAD. Cargo.lock coincide con R4, SHA-256 `EEDD7303771F3691AAADE63CAF113077CD3B6E750370A4C629722C65BEA85E06`. [Manifiesto](../../target/g3-ui-r5/SOURCE-MANIFEST.csv).

**SEC-G1-001 permanece OPEN.** La compilación local y el examen del archivo se registran por artefacto. La corrida física de R5 requiere habilitación y autorización sobre su hash. [Incidente](SEC-G1-001-INCIDENT-REPORT.md) · [ADR 0005](../adr/0005-g3-conditioned-transition.md).
