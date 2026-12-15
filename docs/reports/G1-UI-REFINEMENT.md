# RyftCode — Refinamiento visual de G1

**10 de diciembre de 2026 · Windows x64 · G1 PENDING.** El release refinado conserva la ventana GPUI nativa, DirectX, Alacritty, ConPTY y la supervisión con Windows Job Objects. El gate físico del propietario conserva sus resultados vigentes. [Aceptación manual](G1-MANUAL-ACCEPTANCE.md).

## Registro de cambios

- **Ventana y pestañas.** Se conservó la decoración nativa de Windows. Pestañas, acción de nueva pestaña y herramientas comparten una sola fila interior, con estados activo, inactivo y hover. Los títulos admiten elipsis y tooltip. La decoración nativa sigue siendo la zona de arrastre y mantiene sus controles de ventana.
- **Sidebar.** Arranca en 248 px lógicos. La marca y el eslogan comparten una línea discreta. **New session** usa grafito con hover, y cada fila muestra su nombre, tipo conocido y estado de proceso. El menú **…** ofrece las acciones de sesión. El tipo se elige por la configuración de arranque y persiste tras renombrar.
- **Paneles.** Encabezados de 27 px lógicos, indicador de foco discreto y PID en el tooltip y el menú contextual. **Stop**, **Force quit** y **Close session** mantienen sus confirmaciones. Los divisores tienen un trazo de 1 px y una zona interactiva de 5 px lógicos.
- **Terminal.** GPUI solicita Azeret Mono a peso 400 y conserva los estilos ANSI, el caché de snapshots y las rutas de entrada de terminal. La fuente variable incluye la instancia 400. Los 11 caracteres comunes de trazo fino se dibujan hasta los bordes de celda para evitar cortes entre celdas. Las variantes restantes, el Unicode compuesto y las líneas con negrita o itálica siguen su ruta de shaping. El cursor y esos trazos usan el mismo origen de celda.
- **Controles y atajos.** SVG originales, tooltips con nombres de acción y foco visible. Ctrl+Shift+F12 lleva el foco a las herramientas. Ctrl+Shift+PageUp/PageDown cambia de panel y Ctrl+Alt+PageUp/PageDown reordena pestañas. Ctrl+Shift+M abre las acciones de sesión y Ctrl+Shift+P queda reservado para Command Palette. La barra inferior muestra conteos reales con singular y plural, con espacio libre para futuros datos.
- **Branding.** El build de Windows genera un ICO de 16, 32, 48 y 256 px a partir del isotipo original. El PE contiene `RT_GROUP_ICON #1`, los cuatro iconos y su manifiesto. El icono se observa en la barra nativa de las capturas.

Los botones admiten foco y activación por teclado y las filas del menú contextual presentan nombres en texto. La inspección UI Automation enumeró la barra nativa, el menú del sistema y los botones Minimizar, Maximizar y Cerrar. Los botones personalizados de GPUI quedaron fuera de ese árbol, así que sus nombres para lector de pantalla siguen pendientes. Evidencia en `target/g1-ui-evidence/accessibility/tree.json`.

## Capturas nativas

Todas las capturas nuevas muestran la ventana real al 100 %, con cliente de 1440 × 900 px y DirectX por hardware en NVIDIA RTX 3060 Laptop. Cada caso diagnosticado registró preparación y cierre de sus procesos.

| Estado | Evidencia |
|---|---|
| Antes · paneles lado a lado | [Foundation horizontal](evidence/G1-horizontal-100-percent.jpg) |
| Antes · paneles apilados | [Foundation vertical](evidence/G1-vertical-100-percent.jpg) |
| Después · una terminal | [Terminal única](evidence/g1-ui/single.jpg) |
| Después · dos terminales lado a lado | [Split horizontal](evidence/g1-ui/horizontal.jpg) |
| Después · dos terminales apiladas | [Split vertical](evidence/g1-ui/vertical.jpg) |
| Después · tres sesiones | [Tres terminales](evidence/g1-ui/three.jpg) |
| Después · múltiples pestañas | [Tres pestañas](evidence/g1-ui/tabs.jpg) |
| Después · sidebar colapsada | [Sidebar colapsada](evidence/g1-ui/collapsed.jpg) |
| Después · Codex CLI y PowerShell simultáneos | [Codex y PowerShell](evidence/g1-ui/codex.jpg) |

El primer intento de captura de Codex encontró dos ejecutables instalados. El lanzador ahora selecciona uno antes de construir sus argumentos. El segundo intento mostró la TUI y PowerShell simultáneamente y cerró ambos procesos. El lanzamiento de la TUI no incluyó consultas al modelo.

## Verificación

| Verificación | Resultado | Evidencia |
|---|---|---|
| `cargo fmt --all -- --check`, check, Clippy y release | PASS | Salidas 0 con lockfile y caché offline. Clippy con `-D warnings`. |
| `cargo test --workspace --locked --offline` | PASS | 17 pruebas ordinarias, incluidos modos de entrada y limpieza de descendientes. La prueba nueva de dibujo distingue los trazos soportados del Unicode que conserva shaping. |
| Regresiones opt-in | PASS | Cinco pruebas. PowerShell 7, carga de 20 ConPTY, medida a snapshot, 66 bytes exactos del cliente VT y Codex instalado. |
| Smoke GPUI Foundation | PASS | Tres procesos, foco de GPUI, entrada aislada, cwd y cambio de 63 a 128 columnas observado en PowerShell. Conservación de PID al mover y reabrir. El smoke comprobó la salida de los procesos. |
| Recurso PE, fuente y galería | PASS | Recurso de icono y manifiesto presentes, instancia de fuente 400 y siete imágenes verificadas. |
| `cargo audit` y `cargo deny check` | PASS | Salidas 0. Siguen registrados los 11 avisos de mantenimiento y el aviso de futura incompatibilidad de `proc-macro-error2`. |
| IME, DPI 125/150/200 %, ratón y clipboard físicos, diálogos y cancelación activa de Codex | BLOCKED / NOT TESTED | Se conservan los estados de G1-D01, G1-D02, G1-D03, G1-D04 y G1-D11. La regresión de pegado por transporte verificó bytes en ConPTY. |

Los logs completos se guardaron en `target/g1-ui-evidence`. El release Windows x64 está en `target/g1-ui/release/ryftcode.exe`, SHA-256 `DED83393DECB33663DDF1EF12A88A573038DCC7F4B428036E099EC61C51205B9`. El SHA-256 de `Cargo.lock` permanece `669CC9798B9C1A5996B3CB7A5EC8FF7601228CCB90F46B2C6D62E23EFC6F3938`.

## Reproducción

Desde la raíz del proyecto, con el entorno MSVC x64 configurado:

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked --target-dir target/g1-ui
./tests/fixtures/g1-smoke.ps1 -ExePath target/g1-ui/release/ryftcode.exe -EvidenceDir target/g1-ui-evidence/foundation
./tests/fixtures/g1-ui-preview.ps1 -Case horizontal
```

La última orden admite `single`, `horizontal`, `vertical`, `three`, `tabs`, `collapsed` y `codex`. Abre el caso con procesos reales durante un intervalo breve para tomar una captura y registra el HWND. Para una ronda física del propietario usa la modalidad `-RefinedRelease` del [recolector de aceptación](G1-MANUAL-ACCEPTANCE.md).
