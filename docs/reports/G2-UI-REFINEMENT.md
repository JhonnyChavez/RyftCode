# G2-UI — Refinamiento de Native Agent Workspace

**PENDING · 11 de diciembre de 2026.** El release G2-UI compiló en Windows x64 con Defender activo. El candidato permanece sin abrir hasta completar el contraste independiente de SEC-G1-001. G1 permanece PENDING y el incidente sigue OPEN. [Incidente](SEC-G1-001-INCIDENT-REPORT.md).

## Cambios

- Home centrada con ancho máximo de 704 px lógicos y marca de 52 px en Azeret Mono, con su fallback existente. El launcher usa catálogos reales para proyecto, proveedor y perfil. El nombre de sesión es editable. Sólo se ofrecen los destinos compatibles con el layout. El lanzamiento de agentes conserva el diálogo de confirmación. Custom CLI conserva su validación de ejecutable absoluto.
- Árbol de proyectos plegable, contador de sesiones y sección de sesiones independientes. Los menús concentran operaciones de proyecto y sesión, con los diálogos existentes. La barra de actividad usa controles de 32 px y conserva 44 px de ancho lógico.
- Se conserva la decoración estándar de Windows para los controles de sistema. La barra interior distingue Home de la pestaña de terminal activa. Los controles de split, maximización y movimiento dependen de la capacidad del layout.
- Una vista recuperada presenta el estado sin proceso, el proveedor y el proyecto cuando existen, y el directorio registrado. Abrir PowerShell crea una sesión nueva después de confirmación. Cerrar vista desacopla el panel. Archivar utiliza las reglas de elegibilidad existentes.
- La paleta conserva el registro de comandos y la navegación por teclado. Settings presenta apariencia, terminal y el acceso a la preferencia de avisos. La vista previa de fuente se genera en GPUI. El directorio de un proyecto seleccionado procede del registro local. Un directorio distinto se puede introducir en Custom CLI.
- Se conserva la ruta original al registrar proyectos y la identidad se obtiene de su ruta canónica. Las rutas convencionales cortas pueden mostrarse sin el prefijo extendido. El worker de ConPTY usa la forma corta únicamente si ambas variantes resuelven al mismo destino. Rutas largas o con semántica especial conservan el prefijo. El alcance de los launchers `.cmd` sigue sujeto a la política registrada en el informe G2.

## Geometría

La galería anterior contiene capturas de 1442 × 882 con recorte y de 1442 × 932 con la barra completa. La inspección del layout confirma que la barra tiene una fila reservada y que el contenido central puede contraerse. Esa inspección no identifica la causa del recorte observado. El diagnóstico optativo `RYFTCODE_WINDOW_GEOMETRY=1` registra cambios de rectángulo cliente, bounds de DWM, DPI, viewport lógico y bounds de la barra. El diagnóstico mide geometría de layout. Las dimensiones finales se obtienen de cada captura.

## Validación

| Comprobación | Estado | Evidencia |
|---|---|---|
| Formato Rust y resolución del workspace Windows con lockfile | PASS | Ambos comandos salieron con 0. Se resolvieron 4 miembros y 456 nodos. [Comandos y salidas](evidence/g2-ui/static-checks.txt) |
| Pruebas históricas y 13 capturas del release anterior | PASS histórico | [Informe del release anterior](G2-FINAL-REPORT.md) |
| Formato, check, Clippy estricto y build release del refinamiento | PASS | Códigos 0. [Comprobaciones](../../target/g2-ui-local/evidence/exit-codes.txt) · [Build](../../target/g2-ui-local/evidence/build-release.log) · [Código de salida del release](../../target/g2-ui-local/evidence/release-exit.txt) |
| Auditorías offline | PASS | Ambos comandos salieron con 0. Se conservaron los 11 avisos históricos de mantenimiento. El índice de crates.io no estuvo disponible para `cargo audit`. [Auditorías](../../target/g2-ui-local/evidence/audits-exit.txt) · [Cargo audit](../../target/g2-ui-local/evidence/audit.log) · [Cargo deny](../../target/g2-ui-local/evidence/deny.log) |
| Workspace y exclusión de escritor mediante proceso independiente | PASS | 61 pruebas de la suite principal, cero fallos. El binario auxiliar se ejecutó dentro del caso de exclusión. Se incluye la corrida de 31 pruebas unitarias de almacenamiento y se conservan los 28 PASS históricos. [Resultados](../../target/g2-ui-local/evidence/test.log) |
| Regresiones nuevas de presentación de rutas y cwd en ConPTY | PASS | Cuatro pruebas unitarias y una prueba que comprueba el cwd efectivo en PowerShell por ConPTY. [Resultados](../../target/g2-ui-local/evidence/test.log) |
| Cuatro regresiones optativas | PASS | Dos fixtures VT, sesión PowerShell 7 y carga de 20 sesiones. El primer intento de VT salió con 101 porque faltaba `RYFTCODE_G0_PYTHON`. La repetición con el intérprete instalado salió con 0. [Primer intento](../../target/g2-ui-local/evidence/vt-native.log) · [Repetición VT](../../target/g2-ui-local/evidence/vt-native-python.log) · [PowerShell 7](../../target/g2-ui-local/evidence/pwsh7.log) · [ConPTY ×20](../../target/g2-ui-local/evidence/twenty-conpty.log) |
| Apertura y galería comparativa | BLOCKED | Falta el contraste de compilación independiente de SEC-G1-001. |
| Recorte y geometría, DPI, IME, foco y cancelación de generación activa de Codex | NOT TESTED | Requieren ejecución de la ventana y observación física. El fixture VT verifica su propio compositor de prueba. |
| Arranque, CPU y memoria privada antes/después | NOT TESTED | Falta una muestra del refinamiento en condiciones comparables. |

## Identidad y seguridad del candidato

- Ejecutable `E:\TRABAJOS DEVS\RYFTCODE\target\g2-ui-local\release-build\x86_64-pc-windows-msvc\release\ryftcode.exe`. PE AMD64 de 18 372 608 bytes, sin firma Authenticode. El análisis identificó los recursos y las importaciones de Direct3D 11, DXGI, DWM y DPI. [PE](../../target/g2-ui-local/evidence/release-pe.txt).
- SHA-256 `94C509DE4606D23820FC402BAC415C071C27EA3B73473984114D6959483D4005`, idéntico antes y después del examen. El manifiesto de 112 entradas de compilación tiene SHA-256 `A2C6A93A0648DAB497D77B80A91416D1A4F0E0F3755EE91A802A974D119D5744`. La comprobación posterior detectó cero cambios. El repositorio local carece de HEAD. `Cargo.lock` conserva SHA-256 `A6D7D9E1FBF2F3F38F5E61FBFB472987E164CA16DC771E8649A7C11BDC0B0603`. Rust y Cargo 1.100.1. [Identidad](../../target/g2-ui-local/evidence/release-identity.json) · [Fuentes](../../target/g2-ui-local/evidence/source-inputs.csv) · [Procedencia](../../target/g2-ui-local/evidence/provenance.txt).
- Defender confirmó protección en tiempo real activa antes y después del build, con firmas `1.465.39.0`. El examen personalizado devolvió 0 e informó explícitamente que no encontró amenazas. En el intervalo del examen no aparecieron eventos 1116 ni 1117. La consulta adicional de exclusión del archivo devolvió acceso denegado. [Examen](../../target/g2-ui-local/evidence/defender-scan.log) · [Eventos](../../target/g2-ui-local/evidence/defender-candidate-events.json) · [Consulta de exclusión](../../target/g2-ui-local/evidence/defender-exclusion.log) · [Referencia de MpCmdRun](https://learn.microsoft.com/en-us/defender-endpoint/command-line-arguments-microsoft-defender-antivirus).
- La autorización de apertura está condicionada al cumplimiento de SEC-G1-001. Falta el contraste con una compilación independiente. La galería conserva las imágenes históricas y quedan bloqueadas la apertura y las capturas del refinamiento. [Criterio de habilitación](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo) · [Galería](evidence/g2-ui/README.md) · [Protocolo](G2-MANUAL-ACCEPTANCE.md#repetición-para-g2-ui).
