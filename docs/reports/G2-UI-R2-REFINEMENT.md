# G2-UI-R2 — Home y navegación nativas

**12 de diciembre de 2026 · PENDING.** El propietario autorizó la compilación local de R2. La aceptación visual está BLOCKED hasta completar la verificación de SEC-G1-001. El incidente sigue OPEN. [Procedimiento](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).

## Referencias y decisiones

La captura histórica de RyftCode mostraba el catálogo de proveedores y la navegación a la vez. La referencia de OpenCode aportada por el propietario concentra el contenido en el centro y deja aire alrededor del compositor. El objetivo R2 proporcionado muestra la misma composición con marca propia. Se revisaron esas referencias y la galería histórica. El candidato G2-UI inmediatamente anterior quedó sin abrir, por lo que falta una captura de ese hash para la comparación directa. [Home histórica](evidence/g2-workspace/01-home.jpg) · [Informe anterior](G2-UI-REFINEMENT.md).

| Tarea | Implementación en fuentes |
|---|---|
| R2-01/02 | Canvas #0A0A0A. Wordmark RYFTCODE original construido con paths SVG. GPUI lo tiñe de #191919. El gráfico decorativo carece de manejadores de interacción. |
| R2-03/04 | Grupo centrado con una ligera elevación óptica. Ancho de referencia de 720–900 px lógicos. Compositor de 122 px, 110 en modo compacto, con radio de 12 px. El campo edita un nombre de hasta 80 caracteres. Enter y la flecha comparten la ruta de lanzamiento y la confirmación de agentes. |
| R2-05 | Selector de proyecto debajo del compositor. Permite abrir una carpeta, elegir un registro activo o iniciar una sesión independiente. La ruta está en el tooltip. |
| R2-06/07 | Navegación inicialmente cerrada cuando faltan preferencias. El TOML explícito se respeta. Los botones superiores abren navegación y workspaces. New session y pestañas de terminal distinguen el elemento activo. Se conservó el marco de Windows para mantener los controles, arrastre, Snap Layouts y hit testing del sistema. |
| R2-08/09 | La altura disponible limita primero la marca. Bajo 550 px de compositor, tipo y perfil pasan al menú +. Ese menú también contiene terminal nueva, dos terminales en paralelo, Custom CLI y destino según el layout. El estado inferior permanece en terminales y se muestra en Home al existir avisos o errores. |

Los selectores conservan el catálogo local, las comprobaciones de versión y los perfiles. El tipo elige el primer proveedor disponible de su categoría y permite elegir otro antes de lanzar. La entrada de nombre reutiliza el manejo nativo de texto. La navegación conserva los identificadores de sesión y el layout existente.

## Validación

| Comprobación | Estado | Evidencia |
|---|---|---|
| Formato y metadatos offline Windows x64 | PASS | Ambos comandos devolvieron 0. Cuatro miembros y 456 nodos. [Registro](evidence/g2-ui-r2/static-checks.txt) |
| Estructura de SVG | PASS | Ambos XML contienen paths. El rasterizado GPUI queda pendiente. |
| Cálculo dimensional | PASS | Se evaluaron por separado las fórmulas en PowerShell para 1280 × 720, 1440 × 900 y 1920 × 1080 a 100, 125, 150 y 200 %. Se asumieron 70 px lógicos para chrome y navegación colapsada. Las doce estimaciones caben. [Cálculos](evidence/g2-ui-r2/layout-estimates.csv) |
| Pruebas Rust nuevas | PASS | Dos de geometría, una de entrada Unicode y dos de preferencias y snapshot. [Suite completa](../../target/g2-ui-r2-local/evidence/test.log) |
| Check y Clippy estricto de R2 | PASS | La primera corrida de Clippy salió con 101 por un `return` redundante. Tras sustituirlo por `()`, formato, check y Clippy salieron con 0. [Comandos](../../target/g2-ui-r2-local/evidence/exit-codes.txt) · [Primera corrida](../../target/g2-ui-r2-local/evidence/clippy-initial.log) |
| Auditorías de R2 | PASS | `cargo audit` y `cargo deny` salieron con 0 en modo offline. El primero conservó los 11 avisos de mantenimiento. [Auditorías](../../target/g2-ui-r2-local/evidence/audits-exit.txt) |
| Pruebas del workspace y regresiones optativas | PASS | 66 pruebas principales y cuatro optativas. El primer intento de la suite falló en la prueba Ctrl+C de PowerShell. Pasó al ejecutarla de forma aislada y también al repetir la suite completa después del build. [Primer intento](../../target/g2-ui-r2-local/evidence/test-initial.log) · [Repetición aislada](../../target/g2-ui-r2-local/evidence/ctrl-c.log) · [Comandos](../../target/g2-ui-r2-local/evidence/exit-codes.txt) |
| Build release Windows x64 | PASS | Cargo devolvió 0 en 5 min 33 s. [Build](../../target/g2-ui-r2-local/evidence/build-release.log) |
| Ventana, foco, teclado, DPI, lanzamiento, persistencia, navegación sin reinicios y galería | BLOCKED | Falta el contraste de compilación independiente de SEC-G1-001 y la habilitación de ejecución para el hash R2. |

El SHA-256 de Cargo.lock permanece en `A6D7D9E1FBF2F3F38F5E61FBFB472987E164CA16DC771E8649A7C11BDC0B0603`. Las 61 pruebas principales y cuatro optativas de G2-UI se mantienen como referencia histórica. [Evidencias previstas](evidence/g2-ui-r2/README.md).

## Identidad y seguridad del candidato

- `target/g2-ui-r2-local/release-build/x86_64-pc-windows-msvc/release/ryftcode.exe`. PE AMD64 de 18 422 784 bytes sin firma Authenticode. SHA-256 `B7B986AC6DEE9B74DFE412A7928244A7B62857FFCAF09B6845956C22FFB3E6A4`. [Identidad](../../target/g2-ui-r2-local/evidence/release-identity.json) · [PE](../../target/g2-ui-r2-local/evidence/release-pe.txt).
- El manifiesto de 114 entradas tiene SHA-256 `FDD5C004404E576714222F42965C19CEBA38FA560165B8690F1BA9685013314D`. La comprobación posterior registró cero cambios. El repositorio local carece de HEAD. [Entradas](../../target/g2-ui-r2-local/evidence/source-inputs.csv).
- Defender estaba activo antes del build y después del examen, con firmas `1.465.53.0`. El examen personalizado devolvió 0 e informó que no encontró amenazas. Ningún evento 1116 ni 1117 apareció en el intervalo consultado. El SHA-256 coincidió antes y después. [Estado inicial](../../target/g2-ui-r2-local/evidence/defender-resume.log) · [Examen](../../target/g2-ui-r2-local/evidence/defender-scan.log) · [Eventos](../../target/g2-ui-r2-local/evidence/defender-events.json) · [Estado final](../../target/g2-ui-r2-local/evidence/defender-after.log).

## Archivos

- `assets/brand/ryftcode-wordmark-muted.svg`, `assets/brand/arrow-up.svg` y `crates/ryftcode-app/src/native/theme.rs`.
- En `crates/ryftcode-app/src/native/`, los módulos `form.rs`, `workspace.rs`, `workspace/view.rs` y `workspace/view/home.rs`.
- En `crates/ryftcode-storage/src/`, los módulos `settings.rs` y `layout.rs`.
- Documentación de interfaz, diseño del workspace, progreso, deuda técnica y evidencia R2.
