# G3-UX-R6 — Estado de entrega

**R6.0 aprobada como dirección inicial. Aceptación R6 PENDING. G3 PENDING. SEC-G1-001 OPEN.**

| Alcance | Estado | Resultado |
|---|---|---|
| Auditoría R6.0 | Entregada | Inventario GPUI, estado funcional, comparación de referencias y puntos de riesgo. |
| Especificación y propuestas | PASS | Aprobación del propietario como dirección visual inicial. |
| R6.1–R6.4 | PENDING | Primer incremento local implementado. Aceptación física pendiente. |
| R6.5–R6.7 | NOT TESTED | Mantienen sus dependencias originales. |
| Pruebas de R6 | PENDING | La evidencia del incremento se registra en su sección. Las 127 pruebas corresponden al candidato de estabilización. |
| Aceptación local | NOT TESTED | La matriz manual queda preparada para el nuevo candidato. |
| Integraciones y contraste independiente | BLOCKED | Faltan evidencia externa autorizada, secuencia de ADR 0005 y contraste independiente vigente. |

La inspección documental revisó los 20 originales privados, la captura inicial y las capturas locales de referencia. El adjunto nuevo es idéntico al anterior por SHA-256. El conjunto de evidencias de estabilización conserva sus resultados históricos y su identidad. G4 y G5 quedan fuera de esta entrega. [Auditoría](G3-UX-R6-AUDIT.md) · [Plan y propuestas](G3-UX-R6-IMPLEMENTATION.md) · [Matriz](G3-UX-R6-SETTINGS-MATRIX.md) · [Protocolo](G3-UX-R6-MANUAL-ACCEPTANCE.md) · [Baseline 127](G3-TARGETED-STABILIZATION.md)

## Comprobaciones de R6.0

- PASS · `git diff --check` sobre especificación, roadmap y registro, salida 0. Se comprobaron 34 enlaces locales de la entrega, cuatro PNG de 1200×740 y los 86 IDs de tabla presentes en el roadmap de HEAD.
- PASS · Verificación de solo lectura del candidato histórico, SHA-256 `7C5F3F0D043A4E8FDC7D9531CC4D1B5EDACECC5F204DC4CF0B9C59B7617E526C`. Cargo.lock `EEDD7303771F3691AAADE63CAF113077CD3B6E750370A4C629722C65BEA85E06`, igual a la identidad registrada.
- Las muestras de color de la propuesta dan 17,18:1 para #FAFAFA sobre #171717, 4,94:1 para #A3A3A3 sobre #343434 y 6,26:1 para #0A0A0A sobre #FF5722. Son cálculos sobre tokens sRGB. La comprobación física de controles y UIA queda en R6.7.

## Compilación local de referencia

**Build release Windows x64 PASS.** Cargo 1.100.1 recompiló cuatro paquetes del workspace con el lockfile fijado y caché local de dependencias. Reportó 54,49 s y salida 0. Las 128 entradas del manifiesto de fuentes de estabilización coincidieron. El nuevo artefacto tiene SHA-256 `4C8A11D65E12BBBC7FAEA60B7366A14D99C60E222F6FB92E64EC6D4FEE5C5060`. Defender informó cero amenazas, protección en tiempo real activa antes y después, hash estable y salida 0. La autorización de apertura de este hash está pendiente. La interfaz compilada corresponde al estado previo a la implementación de R6. [Identidad](../../target/g3-r6-baseline-preview/20261218-005449/release-identity.json) · [Comando y código](../../target/g3-r6-baseline-preview/20261218-005449/build-result.txt) · [Build](../../target/g3-r6-baseline-preview/20261218-005449/build.log) · [Defender](../../target/g3-r6-baseline-preview/20261218-005449/defender-scan.json).

## Evidencia del candidato R6.1–R6.4

**Windows x64 · SHA-256 2AE9361FE5CCEB1C9C626019BF6B89D441CE02003ABDFFF4FE2A71DE950B0242.** El hash coincidió tras el examen de Defender, que devolvió 0 sin hallar amenazas. Protección en tiempo real activa antes y después. Se abrió con autorización del propietario en un perfil descartable, con el proyecto Git de prueba y sin consultas a proveedores. La primera muestra de procesos del nuevo PID registró cero hijos. [Identidad](../../target/g3-ux-r6-validation/release-identity.json) · [Arranque](../../target/g3-ux-r6-validation/ui.json) · [Build](../../target/g3-ux-r6-validation/build.log) · [Defender](../../target/g3-ux-r6-validation/defender.log)

| Prueba ejecutada sobre R6 | Estado | Resultado |
|---|---|---|
| Formato, check y Clippy estricto | PASS | Salidas 0. [Comandos](../../target/g3-ux-r6-validation/checks.txt) |
| Suite del workspace | PASS | 128 aprobadas, 0 fallos. Incluye restauración de proyecto con Memory y revisiones, borrado definitivo, Unicode y sesiones PowerShell independientes. [Salida](../../target/g3-ux-r6-validation/tests.log) |
| Regresiones ConPTY optativas | PASS | 4 aprobadas. Incluye VT paste/ratón, interrupciones consecutivas, PowerShell 7 y 20 sesiones. [Comandos](../../target/g3-ux-r6-validation/optatives.txt) |
| Auditorías y release | PASS | Audit y deny offline con salida 0. Audit conserva 11 avisos permitidos. Release Windows x64 con lockfile, salida 0. [Auditorías](../../target/g3-ux-r6-validation/audits.txt) · [Build y código](../../target/g3-ux-r6-validation/build-result.txt) |
| Nueva sesión | PASS visual parcial | Compositor y modos visibles. [Captura real](evidence/g3-ux-r6/native/01-new-session.jpg) |
| Workspace Hub | PASS visual parcial | Se observó el proyecto y el filtro Restored terminals dejó visible la sesión restaurada. Archivo correcto de evidencia pendiente. |
| Settings Center | PASS visual parcial | Se vieron las 14 categorías, se abrió Terminal, se canceló su editor y se volvió al Hub. Archivo correcto de evidencia pendiente. |
| Review y restauración | PASS visual parcial | Se cargó el diff y se observaron los tres bloques, Unicode, contador inicial y terminal restaurada sin proceso. [Captura real](evidence/g3-ux-r6/native/03-review.jpg) |
| Acciones de Review, foco y UIA | BLOCKED | El capturador Windows rechazó nuevos clics con SendInput GetLastError=87 incluso tras recuperar la ventana e intentar el control nativo. No se confirmó físicamente el contador al avanzar ni el nombre accesible. |
| IME, escala, rendimiento completo y OpenCode real | NOT TESTED | Pendientes según matriz y ADR 0005. Las regresiones de backend no prueban aceptación física ni conexión autenticada. |

La salida mostrada durante la automatización incluyó Hub y Settings. Al verificar los JPEG, cuatro archivos eran copias byte a byte de Nueva sesión. Se movieron a la carpeta local de diagnóstico y se excluyeron de la evidencia. Solo se enlazan capturas cuya imagen se verificó. [Hashes de las capturas](../../target/g3-ux-r6-validation/captures.csv) · [Diferencias respecto de las propuestas](G3-UX-R6-IMPLEMENTATION.md#incremento-implementado-r61r64).

G3 sigue **PENDING** y SEC-G1-001 sigue **OPEN**. La aprobación visual del propietario y la evidencia faltante siguen pendientes.

## Seguimiento de validación visual

El propietario aceptó el avance técnico del primer incremento. En el release de seguimiento, Nueva sesión distingue agente, modelo y modo según los datos disponibles y abre Providers & Models sin iniciar un proveedor. Review comienza en el primer bloque. Context presenta agente, modelo y modo reportados, con N/A donde falta información. El selector de modelo negociado, el uso de contexto y OpenCode real permanecen pendientes. Memory sigue accesible como administración local. [Cambios y diferencias visuales](G3-UX-R6-IMPLEMENTATION.md) · [Matriz completa](G3-UX-R6-MANUAL-ACCEPTANCE.md#evidencia-de-seguimiento-r6)

| Verificación | Resultado en el candidato de seguimiento |
|---|---|
| Cargo fmt, check y Clippy | PASS · salida 0. [Comandos](../../target/g3-ux-r6-followup/checks.txt) |
| Suite del workspace | PASS · 129 pruebas de esta revisión, incluida la navegación de hunks. [Salida](../../target/g3-ux-r6-followup/tests.log) |
| ConPTY optativas | PASS · cuatro pruebas en total, incluidos VT e interrupciones consecutivas, PowerShell 7 y 20 sesiones. [Comandos](../../target/g3-ux-r6-followup/optatives.txt) |
| Cargo audit y deny offline | PASS · salida 0. Audit conserva 11 avisos permitidos. [Códigos](../../target/g3-ux-r6-followup/audits.txt) |
| Release Windows x64 y Defender | PASS · hash verificado antes y después del examen. Sin amenazas detectadas y Defender activo. [Identidad](../../target/g3-ux-r6-followup/release-identity.json) · [Build](../../target/g3-ux-r6-followup/build-result.txt) · [Examen](../../target/g3-ux-r6-followup/defender.log) |
| Restauración y terminales paralelas | PASS · cero hijos al abrir. Dos PowerShell lanzados explícitamente desde el shell y PID conservados al volver de Review. [Inicio](../../target/g3-ux-r6-followup/ui-retry.json) · [Captura](evidence/g3-ux-r6/followup/22-parallel-terminals.jpg) |

### Diagnóstico de captura

El candidato anterior volvió a reproducir `SendInput sent 0 of 1 events; GetLastError=87` con clic por coordenadas. En esa ventana el teclado sí abrió la paleta y el Hub y navegó al índice de Settings y a Skills. Tras cerrar aquella corrida y abrir el hash autorizado, el helper actualizado aceptó clics en ventana y diálogo. La causa raíz sigue indeterminada. Win32 documenta 87 como parámetro inválido y exige el tamaño correcto de INPUT, pero la evidencia disponible no identifica la llamada exacta que recibió un argumento inválido. [SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput) · [Código de error Win32 87](https://learn.microsoft.com/en-us/windows/win32/debug/system-error-codes--0-499-)

Cada imagen se guardó con el estado devuelto por la acción correspondiente y se comprobó visualmente antes de incluirla. Hay 22 JPEG íntegros y 22 SHA-256 únicos. Algunas capturas cortan el borde inferior del marco. La aceptación del layout en todas las escalas sigue pendiente. También se confirma el fallo de nombres UIA para los iconos de Review en esta versión de GPUI. [Manifiesto](../../target/g3-ux-r6-followup/capture-manifest.csv) · [Árbol UIA](../../target/g3-ux-r6-followup/review-uia.txt)

**G3 PENDING · SEC-G1-001 OPEN.** Quedan aprobación visual, accesibilidad, otras escalas y validación oficial OpenCode según ADR 0005. El ensayo gráfico excluyó consultas autenticadas a proveedores.

## Product Experience

El candidato Product Experience aprobó 130 pruebas principales y cuatro optativas. La corrida física autorizada registró 32 capturas y preservó dos sesiones reales al navegar al Hub. Escape dejó abierto el menú de Review. G3 sigue PENDING y SEC-G1-001 OPEN. [Informe Product Experience](G3-UX-R6-PRODUCT-EXPERIENCE.md).

