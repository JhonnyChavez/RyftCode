# G2 — Native Agent Workspace v0.2

**Actualización G2-UI.** La galería, hash y resultados de ejecución de este informe pertenecen al release anterior. El candidato G2-UI compiló en Windows x64 y se examinó con Defender. Su identidad, pruebas y bloqueo de apertura están en el informe del refinamiento. [Refinamiento G2-UI](G2-UI-REFINEMENT.md).

**Decisión PENDING · 11 de diciembre de 2026.** El desarrollo de G2 está autorizado. G1 conserva su resultado técnico PENDING y SEC-G1-001 sigue OPEN. La implementación estática del workspace está disponible para revisión de código. [ADR](../adr/0004-native-agent-workspace.md) · [Incidente](SEC-G1-001-INCIDENT-REPORT.md).

| Tarea | Estado | Evidencia o bloqueo |
|---|---|---|
| G2-01 · SQLite y TOML | PENDING | 28 PASS históricos. Corrida actual 31 pruebas unitarias PASS, exclusión entre procesos PASS y smoke normal de persistencia GPUI PASS. Error con TOML inválido cubierto en tests de storage. [Informe de implementación](G2-01-STORAGE-REPORT.md#corrida-local-del-11-de-diciembre-de-2026). |
| G2-02/03 | PENDING | Alta, archivo y restauración de proyectos observados. Recuperación del layout con cero procesos hijos verificada en la repetición controlada. Renombre, deduplicación y retiro de proyectos no repetidos por UI. |
| G2-04/05 | PENDING | Catálogo observado y lanzamiento de PowerShell 5.1 y 7.7.0. Pendientes sondeo explícito, .cmd real y Codex en una sesión autenticada. |
| G2-06 | PENDING | Home, navegación, sidebar, grupos y terminales paralelas observados. Filtros de proceso y búsqueda de sesión pendientes. |
| G2-07 | PENDING | Archivo y recuperación de vista sin relanzamiento observados. Búsqueda y eliminación confirmada pendientes. |
| G2-08 | PENDING | Paleta, renombre y lanzamiento de perfil, fuente 16 px y scrollback 500 confirmados. Matriz de fuentes y persistencia del cambio de ancho pendientes en la ventana. |
| G2-09 | PENDING | Aviso local de proceso detenido observado. Avisos de escritorio y códigos de salida por UI pendientes. |
| G2-10 · Gate MVP | PENDING | Smoke local y galería PASS por autorización del propietario para este hash. Pendientes regresiones físicas y contraste independiente del incidente. |

Las 28 pruebas históricas de almacenamiento conservan su resultado. El propietario autorizó expresamente la compilación y después la apertura local de este hash en Windows x64. Una consulta de solo lectura confirmó antes y después el servicio de Defender, el antivirus y la protección en tiempo real activos, con firmas 1.465.39.0. La comparación independiente del incidente sigue pendiente. [Evolución de G2](G2-WORKSPACE-EVOLUTION.md) · [Evidencia de seguridad](SEC-G1-001-INCIDENT-REPORT.md).

`target/g2-workspace-static-evidence/static-checks.txt` corresponde a una corrida anterior de `cargo metadata --no-deps --format-version 1 --locked --offline`, que sólo enumeró los cuatro crates locales. `target/g2-completion-static-evidence/static-checks.txt` registra `cargo metadata --format-version 1 --filter-platform x86_64-pc-windows-msvc --locked --offline`, con 456 nodos resueltos y salida 0. El lockfile conserva su SHA-256. [Metadatos iniciales](../../target/g2-workspace-static-evidence/static-checks.txt) · [Resolución Windows](../../target/g2-completion-static-evidence/static-checks.txt).

La revisión corrigió la revisión SQLite en memoria tras guardar el workspace durante el cierre, y la reconciliación de un proyecto retirado cuando falla una lectura posterior. En snapshots heredados cuyo panel activo no coincide con el maximizado, la restauración da prioridad al panel visible. Los launchers .cmd mantienen la restricción explícita para rutas con espacios o Unicode.

## Verificación local

| Verificación | Resultado |
|---|---|
| `cargo fmt --all -- --check` | PASS · salida 0 |
| `cargo check --workspace --all-targets --locked --offline` | PASS · salida 0 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | PASS · salida 0 después de corregir Default derivable y el puntero Win32 de recurso de icono |
| `cargo audit --no-fetch --db <advisory-db local>` | PASS en la base local · salida 0, 11 avisos de mantenimiento permitidos, índice crates.io no disponible para la comprobación de registro |
| `cargo deny --locked --offline check` | PASS · salida 0, con advertencias de duplicidad |
| `cargo test --workspace --locked --offline` | PASS · salida 0, 56 pruebas distintas aprobadas y cero fallos. El helper del proceso hijo se ejecutó dentro de la prueba de exclusión. |
| Fixtures optativos VT, PowerShell 7 y 20 ConPTY | PASS · cuatro pruebas adicionales con salida 0 en las tres invocaciones |
| `cargo build --workspace --release --locked --target x86_64-pc-windows-msvc --offline` | PASS · salida 0, 3 min 28 s en esta corrida |
| Smoke GPUI y galería | PASS · 13 de 13 capturas del release autorizado. Cierre, restauración, archivo, perfil y preferencias observados. |

Las auditorías usan el snapshot local de avisos `94bf588e60c2b4779286058de56a44d65725d6ec` del 9 de diciembre de 2026. La revisión de fuentes se identifica por inventario SHA-256, pues el checkout local carece de HEAD. [Códigos de salida](../../target/g2-final-local/evidence/exit-codes.txt) · [Procedencia](../../target/g2-final-local/evidence/provenance.txt).

El round-trip de recuperación con splits anidados, la exclusión de escritores entre procesos, el límite de scrollback y las preferencias parciales se verificaron en las pruebas. La reapertura física de la ventana queda pendiente. Los fixtures VT validaron 66 bytes de bracketed paste y ratón SGR, dos interrupciones consecutivas y la recuperación del compositor de prueba. Se confirmó el cierre de 20 ConPTY. El fixture de Codex autenticado y la muestra optativa de latencia quedaron fuera de esta corrida. [Pruebas del workspace](../../target/g2-final-local/evidence/test.log) · [VT nativo](../../target/g2-final-local/evidence/vt-native.log) · [PowerShell 7](../../target/g2-final-local/evidence/pwsh7.log) · [Carga ConPTY](../../target/g2-final-local/evidence/twenty-conpty.log).

## Artefacto local

- Ruta `E:\TRABAJOS DEVS\RYFTCODE\target\g2-final-local\release-build\x86_64-pc-windows-msvc\release\ryftcode.exe`.
- SHA-256 `35058BAE2966B99682FC15F3EAF79A22F0F6528616ECDBAFD2CC7A6DB4075285`.
- SHA-256 del inventario de 108 entradas de compilación `A390CFBB41F9002489EDC6089D335F89ECD91287087C4884CD7F44F7EAD3D687`. Toolchain Rust y Cargo 1.100.1, destino x86_64-pc-windows-msvc. Los hashes de herramientas locales se conservan como procedencia y no como certificación independiente.
- PE AMD64 de 18 181 632 bytes, con imports DirectX y sin firma Authenticode. Defender analizó el archivo con salida 0 y reportó que no encontró amenazas. El SHA-256 se mantuvo tras el examen.

[Build original](../../target/g2-final-local/evidence/build-release.log) · [Identidad del release](../../target/g2-final-local/evidence/release-identity.json) · [Inventario de fuentes](../../target/g2-final-local/evidence/source-inputs.csv) · [Hashes de herramientas](../../target/g2-final-local/evidence/local-tools-sha256.csv) · [PE e imports](../../target/g2-final-local/evidence/release-pe.txt) · [Defender](../../target/g2-final-local/evidence/defender-scan.log).

El release se ejecutó con autorización específica del propietario para el hash registrado. La repetición controlada restauró dos pestañas y un split al 42,36 %, con cero procesos hijos al arrancar. Tras confirmar el cierre inicial no quedaron los cuatro PowerShell ni sus cuatro procesos auxiliares observados. SQLite y TOML conservaron los dos proyectos, el registro de archivo, el perfil y las preferencias de 16 px y 500 líneas. La galería visual está completa. G2 sigue PENDING por las regresiones físicas pendientes de Codex con Ctrl+C, IME y DPI, además del contraste independiente de SEC-G1-001. G3 queda fuera del alcance. [Matriz y galería](G2-MANUAL-ACCEPTANCE.md) · [Comprobación final](evidence/g2-workspace/final-ui-checks.json).
