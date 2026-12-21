# G3 — Validación local y estabilización

**15 de diciembre de 2026 · G3 PENDING · SEC-G1-001 OPEN.** Compilación, pruebas y ejecución local del SHA-256 autorizado completadas en Windows x64 con Defender activo. El contraste independiente y la aceptación completa de G3 siguen pendientes.

## Alcance y revisión de código

La entrada es el árbol de trabajo sobre `a458f77199730c0ccc625ab34f6de7c4e3b150f2`, incluidos los cambios locales de R2. Se conservan los candidatos históricos, R5, los contratos de Intelligence, GPUI, DirectX, Alacritty, ConPTY, SQLite y ACP. El orden de integraciones de [ADR 0005](../adr/0005-g3-conditioned-transition.md) y las decisiones de [ADR 0007](../adr/0007-independent-intelligence.md) y [ADR 0008](../adr/0008-skills-interoperability.md) siguen vigentes.

| Área | Hallazgo y acción |
|---|---|
| UI, terminal y ownership | La sesión ConPTY crea el proceso en su worker. La UI consulta sus snapshots mediante acceso no bloqueante. Se revisaron el cierre, la cancelación y los caminos de Memory. La corrección R2 conserva el formulario mientras SQLite confirma la escritura. |
| Almacenamiento y migraciones | El worker único usa transacciones y valida versión, integridad y claves foráneas. El modo normal resuelve el perfil mediante Known Folder de Windows. Para aceptación se añadió un destino explícito descartable. El valor inválido falla sin consultar la base habitual. |
| File Explorer y rutas | La lectura de texto comprueba el handle abierto en Windows. La enumeración valida la ruta y luego llama a `read_dir` por nombre. Conserva una ventana de sustitución concurrente de directorios o junctions. Cerrar la carrera requiere enumeración vinculada a un handle, con diseño y pruebas propios. El explorador pasivo actual carece de garantía de sandbox. |
| OpenCode ACP | Se revisaron framing, correlación, límites, cancelación, stderr y ownership del hijo. Los fixtures se ejecutan sin el proveedor real. Persisten la política efectiva y el recorrido autenticado pendientes. |
| Dependencias y licencias | `Cargo.lock` se conserva. Las auditorías usan el snapshot local y la política fijada del proyecto. Los avisos de mantenimiento y compatibilidad futura siguen en seguimiento. |
| Recursos y funciones parciales | El modo de carga integrado permitió medir el arranque, la memoria y la CPU con procesos reales. Siguen pendientes la instrumentación de presentación, el preview combinado de memorias y los componentes de Intelligence reservados por sus ADR. |

`RYFTCODE_G3_VALIDATION_DIR` aísla el SQLite de la aceptación en un subdirectorio `g3-validation-storage` de un destino absoluto que se elige para la corrida. El modo reutiliza el repositorio SQLite y deshabilita el sondeo de versión de proveedores desde la interfaz. La nueva regresión de rutas comprueba el subdirectorio y rechaza rutas relativas o con segmentos padre. El comportamiento normal se conserva cuando la variable está ausente. [Código](../../crates/ryftcode-app/src/native/workspace.rs).

## Pruebas ejecutadas

Windows 11 x64, host `x86_64-pc-windows-msvc`, Rust y Cargo 1.100.1 fijados. La ejecución del workspace fue serial para aislar el entorno de las pruebas. Las auditorías usan la base local de avisos. [Comandos y salidas](../../target/g3-local-validation/checks-final.txt) · [Toolchain](../../target/g3-local-validation/toolchain.txt).

| Comprobación | Estado | Evidencia |
|---|---|---|
| Formato | PASS · 0 | [Log](../../target/g3-local-validation/fmt-final.log) |
| Check del workspace y Clippy estricto all-targets | PASS · 0 en ambos | [Check](../../target/g3-local-validation/check-final.log) · [Clippy](../../target/g3-local-validation/clippy-final.log) |
| Suite del workspace | PASS · 124 pruebas, 0 fallos | [Log](../../target/g3-local-validation/tests-final.log) |
| Fixtures nativos VT y PowerShell 7 | PASS · tres optativas | [VT](../../target/g3-local-validation/vt-final.log) · [PowerShell](../../target/g3-local-validation/pwsh-final.log) |
| 20 sesiones ConPTY | PASS · cuarta optativa. Desde inicio del fixture, listas a 1.319 s, eco a 1.367 s y salida a 1.525 s. | [Log](../../target/g3-local-validation/conpty20-final.log) |
| Auditoría de avisos offline y política de dependencias | PASS · 0 en ambas. Persisten 11 avisos de mantenimiento y el aviso de futura incompatibilidad de `proc-macro-error2`. | [Audit](../../target/g3-local-validation/audit-final.log) · [Deny](../../target/g3-local-validation/deny-final.log) |

Las pruebas acreditan el alcance de sus fixtures, entre ellos SQLite y sus migraciones, ACP simulado, rutas Unicode, diff y operaciones de ConPTY directas. El fixture de 20 sesiones carece de ventana GPUI y no mide la respuesta del frontend.

## Candidato integrado

| Dato | Resultado |
|---|---|
| Compilación offline, con Cargo.lock y destino Windows x64 | PASS · código 0. Primera compilación en salida nueva 291.66 s. Invocación final 182.31 s, incluida la espera del bloqueo de Cargo. |
| Ejecutable | `E:\TRABAJOS DEVS\RyftCode\target\g3-local-validation\release-build\x86_64-pc-windows-msvc\release\ryftcode.exe`, 20 382 208 bytes. |
| SHA-256 | `C3095039CAE1A9A8115104EC71680EA8BE41965464F2CD77ED7E42A3AA28910E` |
| Fuentes | HEAD `a458f77199730c0ccc625ab34f6de7c4e3b150f2` más los cambios locales registrados. 147 entradas verificadas tras el build. SHA-256 del manifiesto `8C7897708D9B0AF73DF4DCA7BCF99485CA52849C25EBD1414184E6619251B026`. |
| Cargo.lock | `EEDD7303771F3691AAADE63CAF113077CD3B6E750370A4C629722C65BEA85E06`. |
| PE y firma | Inspección de cabeceras e imports completada. Authenticode `NotSigned`. |
| Microsoft Defender | PASS en el examen personalizado de este archivo. Código 0, sin amenazas detectadas. Protección en tiempo real activa antes y después. SHA-256 idéntico después del examen. El canal habilitado no mostró 1116 ni 1117 en el intervalo observado. |
| Ejecución local del candidato | PASS. El propietario autorizó este SHA-256. La ventana abrió con Defender activo. Las corridas de carga y las reaperturas verificaron el hash antes de lanzar. |
| Contraste independiente | BLOCKED. Pendiente bajo SEC-G1-001. |

[Identidad](../../target/g3-local-validation/release-identity.json) · [Manifiesto de fuentes](../../target/g3-local-validation/SOURCE-MANIFEST-FINAL.csv) · [Cambios locales](../../target/g3-local-validation/git-status.txt) · [Build inicial](../../target/g3-local-validation/build-release.log) · [Build final](../../target/g3-local-validation/build-final.log) · [Cabeceras e imports](../../target/g3-local-validation/pe-headers-imports.log) · [Herramientas locales](../../target/g3-local-validation/toolchain-fingerprints.json) · [Hashes históricos](../../target/g3-local-validation/historical-candidates.json).

[Defender antes](../../target/g3-local-validation/defender-before.json) · [Examen](../../target/g3-local-validation/defender-scan.log) · [Defender y eventos tras la ejecución local](../../target/g3-local-validation/defender-after-runtime.json) · [Incidente y contraste](SEC-G1-001-INCIDENT-REPORT.md). El hash coincidió tras las pruebas y el canal habilitado registró cero eventos 1116/1117 durante el intervalo consultado. La atribución del incidente sigue abierta.

## Validación física local después de la autorización

| Grupo | Estado | Evidencia observada |
|---|---|---|
| Nueva sesión, Hub y navegación | PASS | Compositor centrado, envío vacío deshabilitado, Hub con búsqueda sobre Recent sessions, inicial del proyecto registrado, menú en cascada y sidebar expandible. [Nueva sesión](evidence/g3-local-validation/01-new-session.jpg) · [Menú](evidence/g3-local-validation/05-menu-file.jpg) · [Sidebar](evidence/g3-local-validation/16-sidebar-expanded.jpg) · [Hub](evidence/g3-local-validation/17-hub-project.jpg). |
| Título Win32 y variante unificada | PASS | Ambas decoraciones visibles en corridas separadas. Maximize/Restore verificados en el modo Win32. Ventana inicial de 1800×1080 px de cliente, escala 125% y viewport lógico 1440×864 según el registro del candidato. [Unificada](evidence/g3-local-validation/04-titlebar-unificada.jpg) · [Win32 maximizada](evidence/g3-local-validation/13-win32-maximized.jpg) · [Geometría](../../target/g3-local-validation/persistence.stderr.log). |
| Matriz completa de R5 | NOT TESTED | Quedan arrastre, resize por borde, controles experimentales más allá de su visibilidad, DPI 100/150/200%, varios monitores, búsqueda del Hub con sesión activa, selección y portapapeles en terminal e IME físico. |
| Settings y Memory personal | PASS | Apertura desde Settings, alta, edición a revisión 2, búsqueda sin coincidencias y reapertura. Se probaron pulsaciones con foco explícito. [Settings](evidence/g3-local-validation/06-settings.jpg) · [Edición](evidence/g3-local-validation/09-memory-edited.jpg) · [Búsqueda](evidence/g3-local-validation/10-memory-search.jpg) · [Reapertura](evidence/g3-local-validation/12-memory-reopened.jpg). |
| Memory por proyecto y módulo | PASS | El ámbito de proyecto excluyó la nota personal y la nota del módulo. En el módulo `src` se guardó `validación → Álamo · 日本語`. Lectura SQLite en solo lectura confirmó contenido, revisión y ámbito, con `quick_check=ok` y cero errores de claves foráneas. [Proyecto](evidence/g3-local-validation/28-memory-project-scope.jpg) · [Módulo](evidence/g3-local-validation/30-memory-module-unicode.jpg) · [SQLite](../../target/g3-local-validation/ui-sqlite-readonly.json). |
| Operaciones físicas restantes de Memory | NOT TESTED | Alta en ámbito de proyecto, aislamiento entre dos proyectos registrados, conflicto de edición, estado pendiente bajo escritura lenta, desactivación y borrado. |
| Terminales paralelas | PASS | Dos paneles visibles con prompts reales. Los fixtures ConPTY verificaron entrada y salida y el modo de carga siguió los PIDs de 2/4/8/20 sesiones. [Dos paneles](evidence/g3-local-validation/03-terminales-fixture.jpg) · [Corridas](../../target/g3-local-validation/performance/runs.json). |
| Interacción en paneles terminales | NOT TESTED | Queda comprobar físicamente foco, teclas, selección, resize y conservación de PIDs al alternar entre Hub y dos terminales. |
| Coding Workspace y revisión | PASS | Alta de `Proyecto Álamo` mediante selector nativo tras un reintento que interactuó con la captura específica del diálogo. Files expandió `src`, Code Viewer mostró Rust y Unicode, Changes distinguió staged/unstaged/untracked y se abrió el diff unstaged en los dos modos. La terminal inferior abrió PowerShell con el directorio sintético. [Files](evidence/g3-local-validation/18-files.jpg) · [Código](evidence/g3-local-validation/19-code-viewer.jpg) · [Changes](evidence/g3-local-validation/20-git-changes.jpg) · [Unificado](evidence/g3-local-validation/21-diff-unified.jpg) · [Paralelo](evidence/g3-local-validation/22-diff-side-by-side.jpg) · [Workspace mixto](evidence/g3-local-validation/23-mixed-workspace.jpg). |
| Cierre y restauración | PASS | Cancel conservó el prompt. Stop sessions and close terminó RyftCode, PowerShell y conhost, verificados por PID. Al reabrir, la pestaña conservó el diff y el panel inferior como vista inactiva. Load leyó el diff bajo demanda. [Aviso](evidence/g3-local-validation/24-close-warning.jpg) · [PIDs antes](../../target/g3-local-validation/mixed-processes-before.json) · [PIDs después](../../target/g3-local-validation/mixed-processes-after.json) · [Layout restaurado](evidence/g3-local-validation/26-layout-restored.jpg) · [Diff recargado](evidence/g3-local-validation/27-diff-restored-loaded.jpg). |
| OpenCode ACP en vivo | BLOCKED | Pendientes identidad y política del proveedor instalado, streaming, Stop y segundo turno. El proveedor y las consultas requieren autorización propia. |

Se usó únicamente un perfil descartable con `RYFTCODE_G3_VALIDATION_DIR` en el entorno de RyftCode. El repositorio sintético de Álamo tenía un cambio staged, otro unstaged sobre el mismo archivo y un README untracked. La primera selección no dejó un proyecto registrado. El reintento confirmó la ruta y devolvió el Hub con Álamo seleccionado. Dos instancias concurrentes del candidato en ese perfil mostraron el aviso de escritor exclusivo en la segunda. La reapertura tras salir ambas permitió leer la revisión guardada. Se conservan 30 capturas nativas. [Fixtures](../../target/g3-local-validation/synthetic-fixtures.json) · [Estado Git](../../target/g3-local-validation/synthetic-git.log) · [Aviso del segundo escritor](evidence/g3-local-validation/11-storage-writer-lock.jpg) · [Hijos de la instancia restaurada](../../target/g3-local-validation/layout-restore-children.json).

En la comparación con [la matriz de referencias de R5](G3-UI-R5-NATIVE-SHELL.md), las capturas confirman la búsqueda encima de recientes, la inicial de proyecto, los accesos de menú y Hub junto a las pestañas y la revisión con terminal inferior. El wordmark y los estados sin proyecto, sin modelo y sin proceso son propios de RyftCode. La aceptación visual con distintos DPI y la interacción nativa completa siguen pendientes.

## Rendimiento

Se ejecutaron seis corridas de `--g0-measure` con 0, 0, 2, 4, 8 y 20 sesiones. Hasta dos terminales se renderizan simultáneamente y las demás son procesos de carga ConPTY. Todas devolvieron código 0 y confirmaron carga completada. Los PIDs de las sesiones esperadas se observaron en cada corrida y al finalizar ya no figuraban activos. [Colector](../../target/g3-local-validation/measure-authorized.ps1) · [CSV y logs originales](../../target/g3-local-validation/performance/) · [Resumen calculado](../../target/g3-local-validation/performance/summary.json).

| Sesiones | Callback GPUI / HWND observado / PTY interactiva (ms) | Pico privado / working set app (MiB) | Pico privado / working set hijos (MiB) | CPU app reposo / carga (%) | CPU hijos reposo / carga (%) |
|---|---:|---:|---:|---:|---:|
| 0 · primera corrida | 451,7 / 593,1 / — | 99,04 / 55,87 | 0 / 0 | 0,07 / — | — |
| 0 · repetición | 431,0 / 546,5 / — | 99,39 / 55,68 | 0 / 0 | 0,17 / — | — |
| 2 | 433,5 / 553,9 / 1364,1 | 122,68 / 73,75 | 136,55 / 171,01 | 0,37 / 1,12 | 0,01 / 0,35 |
| 4 | 410,9 / 544,5 / 1092,2 | 134,18 / 76,91 | 274,20 / 342,33 | 0,07 / 1,21 | 0,04 / 0,52 |
| 8 | 414,3 / 608,1 / 1285,2 | 159,28 / 89,20 | 530,71 / 666,29 | 0,08 / 1,32 | 0,00 / 0,95 |
| 20 | 426,8 / 543,4 / 2076,7 | 236,61 / 120,16 | 1393,79 / 1736,59 | 0,09 / 1,36 | 0,08 / 1,46 |

El HWND se observó por muestreo cada 250 ms aproximadamente. El callback mide el trabajo reportado por GPUI y la marca ConPTY mide la interacción del fixture. La CPU se normalizó por procesadores lógicos. La memoria de hijos agrega los PIDs de PowerShell expuestos por el fixture y su working set puede incluir páginas compartidas. Las dos corridas sin terminales registraron cerca de 99 MiB de memoria privada, por encima de la referencia exploratoria de 80 MiB. No se aisló cuánto corresponde a fuentes, cachés o recursos gráficos.

**NOT TESTED** para arranque con caché de Windows fría, FPS, memoria GPU, latencia de teclado a presentación y tiempo aislado de liberación de handles. El tiempo total del fixture incluye reposo y carga. Los logs permiten reproducir la medición local con el candidato identificado.

## Decisión

**G3 PENDING.** En este equipo quedaron verificados el candidato integrado, el flujo local de revisión, el cierre de los procesos observados y la restauración del workspace sin arrancar la sesión. SEC-G1-001 continúa **OPEN**. Faltan la matriz física indicada, la aceptación del proveedor real y el contraste independiente. G4 permanece sin iniciar.
