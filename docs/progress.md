# RyftCode — Registro de ejecución

## G3 — Agent Conversations & Review

**G3-UX-R6 · Product Experience PENDING.** Formato, check, Clippy, 130 pruebas principales, cuatro optativas, auditorías y build Windows x64 salieron con 0. Se ejecutó el SHA-256 3034D9BD…6E8577E autorizado, con Defender activo después de un examen sin detecciones. Se guardaron 32 capturas reales y se conservaron los PID de dos PowerShell al pasar por Hub. Escape dejó abierto el menú de Review. G3 PENDING y SEC-G1-001 OPEN. [Informe](reports/G3-UX-R6-PRODUCT-EXPERIENCE.md).

**G3-UX-R6 · Seguimiento visual PENDING.** Ejecutado el hash 87BD884B…6E24A4EF con autorización y Defender activo. Pasaron 129 pruebas de esta revisión, cuatro optativas, formato, check, Clippy, auditorías y release. Se verificaron 22 capturas distintas, el contador 1–2–3, diff paralelo/unificado, el aviso Git, Settings y dos terminales con los mismos PID al volver de Review. UIA no expuso nombres de iconos. Fallo 87 reproducido en el candidato anterior y ausente en la nueva corrida. OpenCode ACP real y aceptación del propietario pendientes. G3 PENDING y SEC-G1-001 OPEN. [Informe](reports/G3-UX-R6-FINAL-REPORT.md#seguimiento-de-validación-visual).

**G3-UX-R6.1–R6.4 · Primer incremento local PENDING.** Review compacto, modos de Nueva sesión, filtros del Hub y Settings dedicado. Archivar conserva Memory y sus revisiones. Build, fmt, check, Clippy, 128 pruebas principales nuevas de esta corrida, cuatro optativas y auditorías salieron con 0. Defender activo examinó 2AE9361F…50B0242 sin detectar amenazas. Corrida autorizada, dos capturas verificadas y completitud gráfica pendiente. G3 PENDING y SEC-G1-001 OPEN. [Resultados, evidencias y pendientes](reports/G3-UX-R6-FINAL-REPORT.md#evidencia-del-candidato-r61r64).

**G3-UX-R6.0 · Build local de referencia PASS.** Windows x64, Rust y Cargo 1.100.1, cuatro paquetes recompilados y salida 0. Defender activo, examen sin detecciones y SHA-256 4C8A11D6…E5C5060 estable. La apertura del hash queda pendiente. La compilación corresponde a la interfaz existente previa a implementar R6. [Detalles y logs](reports/G3-UX-R6-FINAL-REPORT.md#compilación-local-de-referencia).

**G3-UX-R6.0 · Entregada para revisión del propietario.** Se inspeccionaron la baseline de 127 pruebas, las 20 referencias privadas, las capturas locales y los contratos GPUI, SQLite y TOML. Se registraron el mapa de navegación, la matriz de preferencias, cuatro propuestas conceptuales y el plan de verificación. La especificación r1.2 queda propuesta. R6.1–R6.7 pendientes de aprobación. G3 PENDING, SEC-G1-001 OPEN. [Auditoría y evidencia](reports/G3-UX-R6-AUDIT.md) · [Estado de entrega](reports/G3-UX-R6-FINAL-REPORT.md).

**15 de diciembre de 2026 · G3-05a/b/c, G3-07a/b e I04 · PENDING.** Se actualizaron los visores GPUI, Git, el split mixto, Memory, el fixture de revisión y el README. El primer candidato agrupó tres cambios distantes. En Windows x64 el corregido 7C5F3F0D…7617E526C pasó 127 pruebas, fmt, check, Clippy y release con salida 0. Con Defender activo se verificaron tres hunks, navegación, divisor y restauración sin hijos. Continúan pendientes los demás DPI, OpenCode en vivo y la validación independiente. SEC-G1-001 OPEN. [Informe, comandos, capturas y hashes](reports/G3-TARGETED-STABILIZATION.md).

**15 de diciembre de 2026 · Validación local G3 PENDING.** Candidato integrado Windows x64 compilado offline. Pasaron 124 pruebas principales, cuatro optativas de ConPTY, formato, check, Clippy y auditorías locales. El propietario autorizó la ejecución del SHA-256 `C3095039CAE1A9A8115104EC71680EA8BE41965464F2CD77ED7E42A3AA28910E`. Con Defender activo se verificaron la interfaz al 125%, Memory personal y de módulo, revisión Git, workspace mixto, cierre de hijos y restauración sin autoarranque. Seis corridas de rendimiento terminaron con código 0 y se conservaron capturas nativas y muestras por proceso. Quedan pendientes los casos físicos de la matriz, las métricas de GPU y presentación, OpenCode en vivo y el contraste independiente. SEC-G1-001 sigue **OPEN**. [Informe, matriz y evidencia](reports/G3-LOCAL-VALIDATION.md).

**15 de diciembre de 2026 · Intelligence r1.1 PENDING.** ADR 0008 formaliza skills.sh y Agent Skills dentro de G4-I10 y mantiene G4 sin autorizar. Se verificaron 147 entradas de compilación local y se corrigió el cierre de Memory mientras espera confirmación de SQLite. Pasaron formato, Clippy y 18 pruebas dirigidas de Memory, migraciones, layout y ACP. Quedan bloqueados el contraste independiente, la aceptación física de R5/Memory y OpenCode en vivo bajo SEC-G1-001 **OPEN**. [Informe y evidencia](reports/G3-INTELLIGENCE-R2-INTEGRATION.md).

**15 de diciembre de 2026 · Intelligence Foundation.** G3-I01/I02/I03 PASS en pruebas de desarrollo. G3-I04 compilado e integrado en Settings, aceptación física BLOCKED. Se añadieron contratos pasivos, memoria local explícita con migración v3 y verificadores sintéticos. Formato, check, Clippy, 122 pruebas principales, cuatro optativas y auditorías offline devolvieron 0. Se conservan Cargo.lock y los hashes R4/R5. SEC-G1-001 sigue OPEN. [Informe](reports/G3-INTELLIGENCE-FOUNDATION.md) · [Comandos](../target/g3-intelligence-foundation/checks-final.txt).

**14 de diciembre de 2026 · G3-UI-R5 PENDING.** Hub con búsqueda integrada y acceso único de cuadrícula, Nueva sesión sin sidebar inicial y título unificado optativo con fallback de Windows. Formato, check, Clippy, 112 pruebas principales, cuatro optativas, auditorías y build Windows x64 offline devolvieron 0. Defender seguía activo y el examen de este candidato informó que no encontró amenazas. SHA-256 `663DCAFB36526C4B52ECE128E81FBAD3AC599708AF146ED7777A63942B63E89E`. R4 conserva su hash. Falta la atribución exacta de las tres capturas del propietario y la corrida física de R5 bajo SEC-G1-001 **OPEN**. [Informe y matriz](reports/G3-UI-R5-NATIVE-SHELL.md) · [Comandos y códigos](../target/g3-ui-r5/checks.txt).

**14 de diciembre de 2026 · G3-UI-R4 PENDING.** Franja de aplicación de 40 px con decoración nativa, Hub en una superficie, menús en cascada y revisión con pestañas, reparto inicial 40/60, lista de cambios ocultable y terminal inferior explícita. Se registraron las 20 comparaciones de referencia. Formato, check, Clippy, 107 pruebas principales, cuatro optativas, auditorías y release offline devolvieron 0. Defender activo informó que no encontró amenazas para el SHA-256 `4930A22A5B72B892F415EAC6C2EBB5F9DD421C823E473753421C6CB3AB4F2E8E`. La ejecución y aceptación visual siguen bloqueadas bajo SEC-G1-001 **OPEN**. [Informe R4](reports/G3-UI-R4-VISUAL-FIDELITY.md) · [Comandos y códigos](../target/g3-ui-r4/checks-final.txt) · [Identidad del release](../target/g3-ui-r4/release-identity.json).

**14 de diciembre de 2026 · A consolidado, B/C implementados dentro del alcance documentado.** Se integraron Master Spec y 20 referencias privadas, se conservaron 54 IDs y se añadieron 12 auxiliares. Hub, compositor dual, menú global y Settings Center reutilizan los servicios existentes. Revisión añadió carga de contexto completo y apertura validada del directorio en Explorer. Formato, check, Clippy, 106 pruebas principales, cuatro optativas, auditorías offline y build x64 devolvieron 0. Defender activo informó que no encontró amenazas. SHA-256 `B7458CE2C0DDB02551F24FFA07866EB5CD75E05094C4D5715F2F974F04B0808C`. La ejecución, captura y aceptación siguen **PENDING** con SEC-G1-001 **OPEN**. [Informe y matriz](reports/G3-UI-UX-INTEGRATION.md).

**14 de diciembre de 2026 · G3-05a/b/c/e y G3-07/07a/b PENDING para aceptación.** Implementadas vistas Files, Code, Changes y Diff con GPUI, lectura pasiva de Git y restauración de referencias de layout 3. Se añadió la excepción de desarrollo paralelo en el ADR 0005. Formato, check, Clippy, 101 pruebas principales, cuatro optativas, auditorías offline y release x64 devolvieron 0. Defender activo informó que el examen del candidato no encontró amenazas. SHA-256 `4D1B77174E69C8FCDD0A6E2077DF9BACB01B94FD64075650420F7DDF3433F34E`. Se preservó el candidato previo. La apertura, el contraste independiente y las pruebas físicas siguen pendientes con SEC-G1-001 OPEN. [Archivos, límites y comandos](reports/G3-NATIVE-CODE-REVIEW.md).

**13 de diciembre de 2026 · compilación local G3, salida 0.** Release Windows x64 compilado offline desde las 152 entradas verificadas. Defender activo antes y después e informe de examen sin amenazas encontradas. SHA-256 `B71F729476FFE28591159CF27107861E8B49C1DE34AACD255A8CA6621D8F5C5D`. El propietario autorizó los builds locales necesarios de RyftCode, autorización registrada en `AGENTS.md`. El candidato no se abrió. SEC-G1-001 y la aceptación real de proveedores siguen pendientes. [Compilación y examen](reports/G3-VALIDATION-UNBLOCK.md#compilación-local-autorizada) · [Proveedores vía ACP](agent-integration.md#proveedores-de-modelos-para-opencode-conversation).

**13 de diciembre de 2026 · G3-03 y G3-05, preparación del contraste.** Se incorporaron verificación de fuentes, kit Windows, protocolo de permisos y contratos de lectura para explorador, Git y diff. La regresión dirigida de cercas Markdown, formato y Clippy de la app devolvieron 0. Las pruebas anteriores de G3 conservan sus resultados. El contraste y la aceptación en vivo siguen **BLOCKED** hasta contar con un Windows x64 independiente autorizado con Defender. [Paquete y resultados](reports/G3-VALIDATION-UNBLOCK.md).

**13 de diciembre de 2026 · G3-03 y G3-05 PENDING para aceptación real.** Se endurecieron los permisos ACP en el adaptador y conversación nativa y se añadió estrés con un hijo Windows supervisado. Formato, check, Clippy estricto, 91 pruebas de workspace, cuatro optativas y auditorías offline devolvieron 0 en las corridas finales. Se conservan los logs de los reintentos y los 11 avisos de mantenimiento. El SHA-256 del release anterior coincide y se empaquetaron localmente las 122 entradas de su manifiesto. Sin Windows x64 independiente autorizado, el contraste SEC-G1-001, la política efectiva y la prueba real siguen bloqueados. [Informe, comandos y artefactos](reports/G3-OPENCODE-LIVE-INTEGRATION.md).

**13 de diciembre de 2026 · candidato local G3.** Release Windows x64, 83 pruebas del workspace, cuatro optativas, formato, check, Clippy y auditorías offline pasaron. Defender informó que no encontró amenazas. SHA-256 `8F6530F9CF371E7E5B07EA4B4862F51CBB71A62255BB77EC25F93F1CE68148E5`. La apertura sigue pendiente del contraste independiente y la habilitación del hash. [Informe de integración y procedencia](reports/G3-03-OPENCODE-ACP.md).

**13 de diciembre de 2026 · G3-03, G3-04 y G3-05 en desarrollo.** Se incorporaron compositor inferior, Markdown nativo, metadatos locales, presentación de modelo y modo según datos ACP, alcance de permisos en modo rechazo y contadores optativos de stderr. Formato, check, Clippy y auditorías offline pasaron. La compilación del release, la ejecución de fixtures y la validación real siguen pendientes de sus autorizaciones. [Informe G3-03](reports/G3-03-OPENCODE-ACP.md).

**12 de diciembre de 2026 · GO CONDICIONADO administrativo.** Se registró la secuencia OpenCode ACP antes de Codex App Server. Se incorporaron contratos de agente, transporte stdio supervisado, adaptador ACP, vista GPUI de conversación y referencias de conversación compatibles con layouts G2. Formato, check, Clippy y auditorías offline pasaron. Los fixtures nuevos se comprobaron con Cargo en modo check. El release nuevo, su ejecución y el streaming real siguen pendientes de autorización. [ADR](adr/0005-g3-conditioned-transition.md) · [Contratos](reports/G3-01-AGENT-ADAPTER.md) · [OpenCode](reports/G3-03-OPENCODE-ACP.md).

## G2 — Native Agent Workspace

**12 de diciembre de 2026 · estabilización Ctrl+C.** La espera del prompt numerado pasó 30 de 30 repeticiones aisladas y también en la suite de 66 pruebas. Las 12 corridas de comparación con 250 ms pasaron. La causa histórica sigue abierta. Las cuatro optativas y las auditorías offline pasaron. Se documentaron los contratos de G3 y sus dependencias pendientes de aprobación. [Informe Ctrl+C](reports/G2-CTRL-C-STABILITY.md).

**12 de diciembre de 2026 · candidato G2-UI-R3 PENDING.** Release Windows x64, formato, check, Clippy estricto, 66 pruebas del workspace, cuatro optativas y dos auditorías offline pasaron. Defender informó que no encontró amenazas y el SHA-256 coincidió antes y después del examen. Apertura y galería pendientes del contraste independiente de SEC-G1-001. [Informe y registros R3](reports/G2-UI-R3-REFINEMENT.md).

**12 de diciembre de 2026 · G2-UI-R3 PENDING.** Composición Home centrada por altura, controles alineados, sidebar con menor contraste y pestañas compactas. Formato y metadatos pasaron. Las 72 estimaciones de geometría se ajustaron al canvas. El binario de pruebas existente de R2 reprodujo una vez la intermitencia de Ctrl+C en ocho corridas aisladas. Compilación R3 y aceptación visual pendientes. [Informe R3](reports/G2-UI-R3-REFINEMENT.md).

**12 de diciembre de 2026 · candidato G2-UI-R2 PENDING.** Formato, check, Clippy estricto, 66 pruebas del workspace, cuatro optativas, release x64 y auditorías offline pasaron. El caso preexistente Ctrl+C falló durante la primera suite y pasó en aislamiento y en la repetición completa. Defender informó que no encontró amenazas en el archivo. SHA-256 `B7B986AC6DEE9B74DFE412A7928244A7B62857FFCAF09B6845956C22FFB3E6A4`. Apertura y galería bloqueadas por el contraste independiente de SEC-G1-001. [Informe R2](reports/G2-UI-R2-REFINEMENT.md).

**11 de diciembre de 2026 · G2-UI-R2 PENDING.** Home, marca vectorial, compositor de nombre, selectores y navegación compacta integrados en fuentes. Formato y metadatos Windows offline devolvieron 0. Se comprobaron dos XML y doce estimaciones dimensionales. Las pruebas Rust nuevas esperan autorización de compilación. La galería sigue bloqueada por SEC-G1-001. [Informe R2](reports/G2-UI-R2-REFINEMENT.md).

**11 de diciembre de 2026 · candidato G2-UI PENDING.** Formato, check, Clippy estricto, 61 pruebas del workspace, cuatro optativas, release x64 y las dos auditorías offline pasaron. Privilegios y estado de Defender se mantuvieron. El examen personalizado informó cero amenazas detectadas y el SHA-256 se mantuvo en `94C509DE4606D23820FC402BAC415C071C27EA3B73473984114D6959483D4005`. Falta el contraste independiente exigido por SEC-G1-001. El candidato permanece sin abrir y la galería nueva está bloqueada. [Informe del refinamiento](reports/G2-UI-REFINEMENT.md) · [Evidencia original](../target/g2-ui-local/evidence).

**11 de diciembre de 2026 · G2-UI PENDING.** Se refinaron Home, menú de proveedor, árbol de sesiones, pestañas, paleta, Settings y vista recuperada. Se prepararon regresiones Windows para la presentación de rutas y el cwd real de ConPTY, y un diagnóstico de geometría. Formato y metadatos Windows offline devolvieron 0. Se conservan el lockfile y las 13 capturas del release anterior. La compilación, las regresiones y la evidencia del nuevo candidato requieren autorización. [Informe G2-UI](reports/G2-UI-REFINEMENT.md) · [Resultados estáticos](reports/evidence/g2-ui/static-checks.txt).

**11 de diciembre de 2026 · aceptación visual local · G2 PENDING.** El propietario autorizó abrir el hash verificado del release con Defender activo. Galería 13/13. Se observaron cuatro PowerShell en paralelo, cierre sin los ocho PID propios registrados, restauración controlada de dos pestañas sin procesos hijos, configuración persistente y archivo de una sesión terminada. Quedan regresiones físicas y contraste independiente de SEC-G1-001. [Matriz visual](reports/G2-MANUAL-ACCEPTANCE.md#galería-visual) · [Informe final](reports/G2-FINAL-REPORT.md).

**11 de diciembre de 2026 · build final local · G2 PENDING.** Defender activo confirmado y revisión de código integrada. Formato, check, Clippy estricto, 56 pruebas del workspace, cuatro optativas y release x64 pasaron. Auditorías offline con los 11 avisos históricos de mantenimiento. SHA-256 del release `35058BAE2966B99682FC15F3EAF79A22F0F6528616ECDBAFD2CC7A6DB4075285`; Defender no encontró amenazas en ese archivo. La autorización de apertura requiere contraste independiente conforme a SEC-G1-001. [Informe y logs](reports/G2-FINAL-REPORT.md).

**11 de diciembre de 2026 · finalización e integración G2 · PENDING.** Se incorporaron sondeo explícito de versiones con límites de tiempo y salida, lanzamiento restringido de .cmd, ajustes de fuente, tamaño y scrollback, renombre de perfiles y avisos de escritorio optativos. Terminal, app y storage contienen regresiones nuevas aún sin ejecutar. En Windows, formato y metadatos offline del destino x64 salieron con 0. El lockfile mantiene su SHA-256, con 4 crates del workspace y 456 nodos resueltos en Windows. La matriz documenta 13 capturas previstas. Windows PowerShell devolvió código 1 al consultar Defender por CIM. Sigue pendiente un entorno independiente autorizado y la revisión de un candidato por hash. [Resultados estáticos](../target/g2-completion-static-evidence/static-checks.txt) · [Informe final](reports/G2-FINAL-REPORT.md) · [Protocolo visual](reports/G2-MANUAL-ACCEPTANCE.md).

**11 de diciembre de 2026 · G2 PENDING.** Home GPUI, Activity Bar, proyectos SQLite, restauración desde el último cierre normal, CLI por PTY, archivo de sesiones, perfiles de lanzamiento, avisos de proceso, sidebar y Command Palette preparados en código. Se mantuvieron migraciones, Cargo.lock, el parche Alacritty y los resultados históricos. En Windows, `cargo fmt --all -- --check` y `cargo metadata --no-deps --format-version 1 --locked --offline` salieron con 0. Se verificaron cuatro SVG, vínculos locales de seis documentos y el SHA-256 del lockfile. SEC-G1-001 continúa OPEN y la compilación, pruebas nativas, capturas y candidato siguen pendientes. [Evidencia estática](../target/g2-workspace-static-evidence/static-checks.txt) · [Informe de evolución](reports/G2-WORKSPACE-EVOLUTION.md) · [ADR](adr/0004-native-agent-workspace.md).

**11 de diciembre de 2026 · integración final G2-01 PENDING.** Se corrigió la carrera de cierre durante la apertura asíncrona de SQLite. Se escribieron pruebas para un árbol de core con 32 sesiones y profundidad cinco, y para la exclusión y liberación del bloqueo entre procesos Windows. El resultado histórico conserva 28 PASS. Las pruebas nuevas, el workspace y el candidato requieren un entorno autorizado. [Integración final](reports/G2-01-STORAGE-REPORT.md#integración-final-preparada-en-código).

**11 de diciembre de 2026 · G2-01 PENDING · 28/28 pruebas de almacenamiento PASS en este equipo Windows.** La corrida local autorizada validó reapertura de 20 sesiones, persistencia, migraciones, bloqueo de escritor, backup y recuperación. Pasaron formato del workspace y Clippy del crate. Quedan la validación del workspace, el smoke GPUI y la revisión de un candidato. [Informe](reports/G2-01-STORAGE-REPORT.md#corrida-local-del-11-de-diciembre-de-2026).

**10 de diciembre de 2026, 17:02 · G2-01 PENDING.** Defender confirmó que el examen completo se interrumpió (`1002`) a las 16:58:51. Detectó y puso en cuarentena `Trojan:JS/FakeCaptcha!AMTB` en la caché de Brave. La consulta posterior mostró cero amenazas activas. Continúa el bloqueo de validación en el equipo habitual y siguen pendientes las 28 pruebas. [Evidencia Defender](reports/SEC-G1-001-INCIDENT-REPORT.md#eventos-y-estado-de-defender).

**Seguimiento de G2-01 · PENDING.** Completada la revisión independiente estática. Se endureció la validación en lectura de esquemas alterados, FK huérfanas y referencias de proyectos en layouts. Se añadieron dos pruebas, incluida la reapertura de 20 sesiones distribuidas en cinco pestañas. `rustfmt --check` salió con 0 y se validaron por SHA-256 los seis archivos de dependencias nuevas. Quedan 28 pruebas por ejecutar. El examen de Defender seguía sin resultado a las 16:51 y esta sesión no tiene un Windows x64 independiente habilitado. [Informe actualizado](reports/G2-01-STORAGE-REPORT.md).

**G2-01 · PENDING.** Implementación estática de `ryftcode-storage` e integración al arranque y cierre nativos. Se incorporaron dos migraciones, repositorios, WAL, lock de raíz, revisión de layouts, TOML atómico, backup y recuperación. Se contrastaron seis checksums nuevos y la integridad estructural de los manifiestos y del lockfile. `rustfmt --check` directo devolvió 0 para los archivos Rust editados. Las 26 pruebas nuevas y la compilación quedan pendientes de un entorno confiable autorizado. [Informe G2-01](reports/G2-01-STORAGE-REPORT.md).

**10 de diciembre de 2026 · inicio GO CONDICIONADO · G2 PENDING.** El propietario autorizó G2 y conservó el resultado técnico PENDING de G1. Se inspeccionaron las fuentes y contratos de G1 y se documentaron el alcance y el contrato SQLite/TOML de G2-01. Defender registró el inicio del examen completo a las 12:30:01, sin evento de finalización disponible en la consulta. No se identificó un entorno independiente confiable en esta sesión. SEC-G1-001 sigue abierto y la implementación, build y ejecución quedan pendientes de un entorno autorizado. [ADR](adr/0003-g2-conditioned-start.md) · [Informe G2](reports/G2-FINAL-REPORT.md).


## G1 — Foundation

### SEC-G1-001 · Incidente de seguridad

**10 de diciembre de 2026 · OPEN · G1 PENDING.** Los eventos 1116/1117 confirman `Trojan:Win32/Bearfoos.A!ml` (`2147731250`) y cuarentena correcta del release G1-MA-09 y del ejecutable de caché asociado. Defender estaba activo en modo normal y en esa consulta aún no tenía registrado un examen completo. La causa sigue sin confirmar. Se inspeccionaron tres PE anteriores, se verificaron 445 archivos de crates contra el lockfile y se documentó un build independiente. [Informe SEC-G1-001](reports/SEC-G1-001-INCIDENT-REPORT.md).

**Seguimiento.** El propietario informa que el examen completo está en curso. Se conserva la hipótesis de falso positivo con SEC-G1-001 abierto. Se contrastaron las 17 filas de aceptación con el CSV original y se verificó que están presentes todos los archivos de evidencia enlazados en el CSV. El parser de PowerShell revisó cinco fixtures sin errores de sintaxis. Quedó preparado el orden de los casos físicos P0 pendientes. [Pendientes G1](reports/G1-MANUAL-ACCEPTANCE.md#pendientes-para-la-próxima-corrida).

### Refinamiento G1-UI

**10 de diciembre de 2026 · validación automatizada PASS · gate G1 PENDING.** G1-03 a G1-06 recibieron chrome compacto y menús contextuales sobre la implementación existente. Formato, check, Clippy, 17 pruebas ordinarias, cinco opt-in, build release, auditorías y smoke nativo pasaron. Se inspeccionaron siete capturas reales al 100 %, se verificó el recurso de icono en el PE y se preservó Cargo.lock. Release en `target/g1-ui/release/ryftcode.exe`, evidencias en `target/g1-ui-evidence`. Las pruebas físicas mantienen sus estados. [Informe y galería](reports/G1-UI-REFINEMENT.md) · [Aceptación manual del release refinado](reports/G1-MANUAL-ACCEPTANCE.md).

### Aceptación física del propietario

**10 de diciembre de 2026 · repetición física G1-MA-09 PASS · G1-D04 cerrado en aceptación funcional.** El propietario confirmó el protocolo y la traza del release de diagnóstico registró tres Ctrl+C, entrada posterior en el mismo proceso de Codex y salida con código 0. La corrida original G1-UI conserva su FAIL. G1 sigue PENDING. [Evidencia de la repetición](reports/evidence/g1-acceptance/G1-MA-09-retest-owner.txt).

**10 de diciembre de 2026 · uso del binario de diagnóstico BLOCKED por cuarentena.** La captura del propietario confirma que Microsoft Defender puso en cuarentena el ejecutable con nivel Grave y categoría Caballo de Troya. El archivo está ausente. El release G1-UI y Cargo.lock conservan los hashes registrados. [Incidente y hash original](reports/G1-MA-09-BUGFIX.md) · [Captura](reports/evidence/g1-acceptance/G1-MA-09-defender-quarantine.png).

**10 de diciembre de 2026 · G1-MA-09 FAIL · G1-D04 abierto.** El propietario canceló una generación activa y perdió la entrada al compositor de Codex. La matriz registra 1 PASS, 1 FAIL, 8 BLOCKED y 7 NOT TESTED. Se confirmó que el cliente VT local conserva el PID, recibe dos interrupciones y acepta texto entre ellas. Se compiló `target/g1-ma09/release/ryftcode.exe` con una traza opcional que permite localizar el fallo en la prueba física. La causa del incidente con Codex sigue sin confirmar. Formato, check, Clippy, 17 pruebas ordinarias, cinco opt-in locales, build y auditorías salieron con 0. El smoke visible verificó `pass=true closed=true`. [Informe, release y repetición física](reports/G1-MA-09-BUGFIX.md).

**G1-MA-08 PASS.** El propietario reportó los cuatro indicadores del cliente VT en PASS y confirmó que seleccionó con Shift y copió `VT-INPUT-READY` a Bloc de notas. Se cerró G1-D03. El CSV registra 1 PASS, 9 BLOCKED y 7 NOT TESTED. [Evidencia](reports/evidence/g1-acceptance/G1-MA-08-vt-owner.txt).

La corrida del 10 de diciembre sobre el release refinado guardó observaciones para los 17 casos. Smoke nativo, lifecycle, búsqueda, selección y pegado y VT/Codex salieron con código 0. GPUI registró escala 1,25, cliente 1800 × 1080 y resize de PowerShell de 63→128 columnas. La captura parcial deja inconclusa la barra inferior. Solo se detectó el perfil `en-US 0409:00020409`. La matriz física quedó con 10 BLOCKED y 7 NOT TESTED. [Resultados](reports/G1-MANUAL-ACCEPTANCE.md#matriz-de-la-corrida).

La comprobación posterior confirmó PowerShell 7.7.0, registró una corrida del recolector para el release refinado y verificó el HWND de un arranque normal durante la prueba. `installed_pwsh_round_trip` pasó en ConPTY con código 0. Registros en `target/g1-evidence/powershell7-acceptance`. La matriz física conserva sus estados.

**PENDING.** Se publicó el protocolo G1-MA-01 a G1-MA-17 y el recolector local. Las filas arrancan en NOT TESTED. G1-D01 a G1-D04 y G1-D11 requieren observación real. La excepción para G1-D05 a G1-D07 queda pendiente de aprobación expresa. Se conserva el release existente, sus métricas y el Cargo.lock. [Protocolo y matriz](reports/G1-MANUAL-ACCEPTANCE.md).

El recolector se verificó en PowerShell 7 con `-NoLaunch`, registro de estados, historial y rechazo de evidencias inválidas o de un release ausente o con otro SHA-256. La sintaxis validó en Windows PowerShell 5.1, que rechazó cargar el script por AuthorizationManager en el entorno de prueba. El protocolo usa `pwsh.exe`. Estas comprobaciones pertenecen al recolector. Los resultados físicos siguen pendientes.

**10 de diciembre de 2026 · Gate PENDING.** GPUI nativo, árbol y registro dinámico de sesiones implementados. El smoke inicial validó foco, tres procesos ConPTY, cwd, resize real y cierre de vistas sin respawn. Cargo check, fmt, Clippy, test, release, cargo audit y cargo deny dieron salida 0. Pasaron 16 pruebas ordinarias y cinco opt-in. Release en target/g1-final/release/ryftcode.exe, evidencia en target/g1-evidence. Los P0 de interacción y compatibilidad se conservan para el cierre. [Informe G1](reports/G1-FINAL-REPORT.md) · [ADR](adr/0002-g1-foundation.md).

| ID | Estado | Evidencia |
|---|---|---|
| G1-01 | PASS | ryftcode-core, dos pruebas de identidad, movimiento y límites de layout. |
| G1-02 | PASS | start_in, eventos, cwd real, parada y auditoría de descendientes. |
| G1-03 | PASS | Chrome GPUI, tokens/SVG, ventana al 100 % y DirectX por hardware. |
| G1-04 | BLOCKED | Búsqueda literal y navegación funcionales en sesiones activas. Pendiente interacción física e IME. |
| G1-05 | PASS | Smoke de movimiento, split, maximización y resize observado desde el hijo. |
| G1-06 | BLOCKED | La vida de un proceso continúa tras cerrar su vista. Pendientes comprobaciones físicas de TUI y diálogos en G1. |
| G1-07 | BLOCKED | Release y suites disponibles. Cierre condicionado a evidencias P0. |

La versión final se identificó por SHA-256 `675C6BDAD65F672DBA90864EFBD81549C5019DD0E2E3693C4BAAAFB2F69D7793`. Las corridas 0/2/4/8/20 de G1 y el smoke final salieron con código 0. El caso de dos sesiones midió 426,46 ms hasta HWND, 995,54 ms hasta ida y vuelta con PowerShell y 101,70 MiB privados. Se conservó un timeout de la prueba opt-in de Codex y las tres repeticiones aprobadas después de ajustar el sincronismo. Los logs finales están en `target/g1-evidence/final`. [Split horizontal](reports/evidence/G1-horizontal-100-percent.jpg) · [Split vertical](reports/evidence/G1-vertical-100-percent.jpg) · [Métricas](reports/evidence/G1-metrics.json).

## G0 — Evidencia

**9 de diciembre de 2026 · Windows x64 · Gate PENDING.**

El [informe final](reports/G0-FINAL-REPORT.md) contiene la evidencia vigente y el checklist manual de G0-06 y G0-07. Las ejecuciones de la primera iteración se conservan debajo como historial.

### Autorización de transición

El propietario aprobó **GO CONDICIONADO para iniciar G1**. El resultado técnico original de G0 permanece **PENDING** con sus evidencias. Compatibilidad e interacción deben resolverse antes del gate de G1. Las mediciones exploratorias pueden diferirse con justificación técnica registrada. [Deuda transferida](technical-debt.md).

| ID | Estado | Evidencia y límite |
|---|---|---|
| G0-01 | PASS | `git status --short --branch`, inventario de Windows y `Get-Command`. La carpeta original contenía el paquete documental. `git init --initial-branch=main` creó el repositorio local. |
| G0-02 | PASS | GPUI 0.2.2 y Alacritty Terminal 0.26.0 compilados juntos con Rust 1.100.1. `cargo tree --target x86_64-pc-windows-msvc --locked --offline -i gpui` mostró un único GPUI. Revisión de candidatos y licencias directas en el [ADR](adr/0001-g0-stack-windows.md). |
| G0-03 | PASS | Lock generado, dependencias verificadas por Cargo, builds MSVC x64 debug y release y pruebas offline. |
| G0-04 | PASS | Captura y smoke del release corregido al 100 %. Barra inferior completa, Azeret Mono e Inter y DirectX acelerado en la RTX 3060. Los demás DPI quedan en G0-07. |
| G0-05 | PASS | Pruebas Rust nativas con PowerShell 5.1 y 7.7, resize por sesión observado desde el hijo, truecolor, UTF-8 fragmentado y salida del fixture. Sonda Win32 independiente adicional, salida 0. |
| G0-06 | PASS | El propietario confirmó el cambio de panel y el copiado y pegado en la ventana. Las pruebas Rust cubren selección multilínea, pegado por ConPTY y clasificación de atajos. |
| G0-07 | BLOCKED | Cliente VT y Codex CLI 0.147.0 aprobaron ConPTY. El release abrió Codex y PowerShell en ventana GPUI. Quedan IME nativo con un perfil de composición, DPI 125/150/200 % con evidencias independientes y las comprobaciones físicas de TUI. |
| G0-08 | PASS | Arranque parcial en ambas posiciones, árbol de procesos y salida normal o inesperada, Stop, Force quit y `Drop` verificados. La prueba final midió 95→95 handles y 0→0 workers de sesión. |
| G0-09 | BLOCKED | Se midieron arranque, CPU, privada, working set y GPU por PID en cinco escenarios hasta 20 ConPTY. PresentMon 2.6.1 salió con código 6 porque Windows denegó iniciar la traza ETW. FPS, tiempos de frame y p50/p95 tecla→presentación quedan bloqueados. |
| G0-10 | BLOCKED | Decisión **PENDING**. Primer ID por completar G0-07, con las comprobaciones pendientes del informe. |

## Validación final de G0

- G0-07. `crates/ryftcode-terminal/src/session.rs` fija el entorno de terminal únicamente en el hijo. `native/mod.rs`, `native/smoke.rs` y `app-smoke.ps1` abren y verifican Codex real en el release, en modo opt-in, con salida 0. La prueba dirigida confirmó UTF-8, entrada aislada, flechas, resize, reacción local a Ctrl+C y `/exit` con código 0. El fixture VT volvió a aprobar sus 66 bytes exactos y añadió un modo manual que restaura los modos de consola. Evidencia en `target/g0-evidence/final-measure/conpty-validated.txt` y `codex-window-validated`.
- G0-09. `native/measure.rs` y `tests/fixtures/g0-measure.py` registran arranque y carga mediante QPC, memoria y CPU por PID mediante Win32 y memoria GPU mediante PDH. Las corridas 0/2/4/8/20 terminaron con salida 0. Se separaron los hitos de GPUI y Alacritty de la presentación ETW. El informe conserva la tabla, la restricción de ETW y el análisis del objetivo exploratorio de 80 MiB. Evidencia en `target/g0-evidence/final-measure`.
- G0-09. Se repitieron las auditorías offline y se registraron 11 avisos de mantenimiento. El [informe](reports/G0-FINAL-REPORT.md) incluye las rutas transitivas de `async-std` y `proc-macro-error2`. El parche vendorizado de Alacritty conserva revisión, checksum, licencia y regresiones de ciclo de vida.
- G0-09. `cargo fmt --all -- --check`, `cargo check --workspace --all-targets --locked --offline`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, build release, cargo-audit y cargo-deny salieron con código 0. Pasaron 13 pruebas ordinarias y las dos regresiones dirigidas de TUI. Logs `quality-*.txt` en `target/g0-evidence/final-measure`. Release Windows x64 en `target/g0-final/release/ryftcode.exe`, SHA-256 `AEDCB92EDF8AC957CF3F1ED0EC85B850CFAE19BBAB7B8571143329443C36547D`.
- G0-10. Se mantiene PENDING. El [ADR](adr/0001-g0-stack-windows.md) registra el contrato de terminal para el hijo, el uso de QPC/ETW/PDH y la investigación de memoria. El informe incluye los pasos manuales de cierre y los comandos reproducibles.

## Segunda iteración de G0

- Prueba adicional de G0-07 con el cliente VT de `tests/fixtures/native-vt-input.py`. PASS por ConPTY real con 66 bytes exactos. PASS del manejo unitario de commit y cancelación IME. Formato, Clippy, 13 pruebas y release alterno pasaron. El ejecutable actualizado está en `target/g0-vt-ime/release/ryftcode.exe`, porque Windows devolvió acceso denegado al sustituir el anterior. Evidencia en `target/g0-evidence/vt-ime`.

- `cargo fmt --all -- --check`, `cargo check --workspace --all-targets --locked --offline`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline` y `cargo build --workspace --release --locked --offline` terminaron con salida 0. La primera prueba de lifecycle contó un hilo total adicional. La regresión final distinguió mediante Win32 los tres workers propios vivos de los hilos ajenos a la sesión y comprobó su salida. Resultado de la regresión final: 95→95 handles, 6→7 hilos totales y 0→0 workers propios.
- `cargo audit` 0.23.0 y `cargo deny` 0.22.3 ejecutados con salida 0. El acceso HTTPS desde fuera del aislamiento permitió descargar y verificar ambos binarios y RustSec en caché local. RustSec reportó 11 avisos de mantenimiento. Cargo-deny conserva avisos de versiones duplicadas y aprobó advisories, bans, licencias y fuentes. Nuevo `deny.toml` y copia parcheada de Alacritty con procedencia en `vendor/alacritty_terminal/RYFTCODE-PATCH.md`.
- [Captura al 100 %](reports/evidence/G0-100-percent.jpg). Win32 informó 1440 × 900 píxeles físicos y GPUI 1440 × 900 unidades lógicas. Los registros vigentes están en `target/g0-evidence/completion`. Release SHA-256 `E96B6872E456720A13882B463940ACC69BC7AA90DCBB0D4DA163046CA4DF4D6A`.
- Se midieron 478.6 ms al primer frame, 1631.7 ms hasta ambos fixtures, 111.32 MiB privados, 75.15 MiB de working set y 0.467 % CPU idle. Carga de 20 sesiones lista en 1.182 s, con salida total en 2.302 s. Latencia entrada→snapshot de 18.87 ms mediana y 32.78 ms p95 en 40 muestras.

## Entorno de la primera iteración

- Windows NT 10.0.26300.9974 x64. Intel Core i7-12700H, 20 procesadores lógicos. NVIDIA RTX 3060 Laptop, driver 32.0.16.1088, e Intel Iris Xe, driver 31.0.101.3962, según el registro.
- Git 2.54.0.windows.1, Windows PowerShell 5.1.26100.9818, PowerShell 7.7.0 y Codex CLI 0.147.0. En la primera iteración la CLI se verificó solo por versión. Prueba interactiva **NOT TESTED** en esa iteración.
- Rust 1.100.1 `20ddd0171`, host `x86_64-pc-windows-msvc`, LLVM 23.1.5. MSVC 19.44.35230 x64, SDK 10.0.26100.9457 y `fxc.exe` extraídos en la caché ignorada `.g0-local/`. Se usó el Rust LLD distribuido con el toolchain para enlazar. El propietario autorizó preparación aislada del SDK y sus términos. No se modificaron permisos, configuración global ni PATH persistente.
- El sandbox de comandos alteró el arranque por ConPTY y la sonda no recibió la salida esperada. La misma sonda se ejecutó con permiso de proceso fuera del sandbox, sin red, con salida 0. No se extrapola el fallo del sandbox al backend nativo.

## Comandos confirmados

| Comando | Salida | Observación |
|---|---:|---|
| `python tests/fixtures/conpty-host-probe.py` | 0 | ConPTY Win32 directo. Dos PowerShell 5.1 (PID 40260 y 27684), 93 y 107 columnas, entrada aislada, exit 7 y 9. |
| `cargo generate-lockfile` y `cargo fetch --locked --target x86_64-pc-windows-msvc` | 0 | 596 paquetes en el lock multiplataforma. La aplicación conserva un único GPUI. |
| `cargo test -p ryftcode-terminal --locked --offline` | 0 | Primera ejecución corregida, 1 prueba de emulación y 3 de ConPTY pasaron. La primera compilación salió 101 por un `Default` inexistente en `FairMutex`, corregido. |
| `cargo build -p ryftcode --locked --offline` | 0 | Build debug de la ventana, tras sustituir una llamada no disponible en GPUI 0.2.2. Rust emitió un aviso de futura incompatibilidad en `proc-macro-error2` 2.0.1. |
| `cargo fmt --all -- --check` | 0 | Formato de todo el workspace. |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | 0 | Workspace sin advertencias de Clippy. El primer intento válido detectó dos ajustes de estilo del renderer y el handler de teclado, corregidos. |
| `cargo test --workspace --locked --offline` | 0 | 1 prueba de emulación y 6 integraciones de ConPTY pasaron. Las tres pruebas opt-in pasaron en sus ejecuciones dirigidas. |
| `cargo build --workspace --release --locked --offline` | 0 | Primer build completo en 2m 59s. Rebuild final en 2.80s con `fxc` y `rc` del SDK oficial. |
| `tests/fixtures/app-smoke.ps1 -EvidenceDir target/g0-evidence/release-1` y `release-2` | 0 | HWND visible desde el runner, callback de frame, ambos fixtures completos y ambos handles de PowerShell señalizados tras salir. |
| `tests/fixtures/app-smoke.ps1 -EvidenceDir target/g0-evidence/final` | 0 | Release final. Captura real en `target/g0-evidence/final/ryftcode-125dpi.jpg` (1442 × 882), ambos shells terminaron y los logs se guardaron en el mismo directorio. El borde inferior de la captura corta parte del texto de la barra de estado. |
| `cargo test -p ryftcode-terminal --locked --offline twenty_sessions_stay_live_and_exit -- --ignored --nocapture` | 0 | 20 PID distintos, cada shell devolvió el marcador correspondiente y los 20 terminaron con código 0. |
| `cargo test -p ryftcode-terminal --locked --offline installed_pwsh_round_trip -- --ignored` | 0 | `RYFTCODE_G0_PWSH` tomó la ruta de PowerShell 7 instalada. Entrada y salida verificadas en ConPTY, exit 0. |
| `cargo test -p ryftcode-terminal --locked --offline powershell_input_to_snapshot_latency -- --ignored --nocapture` | 0 | 40 muestras, mediana 21.87 ms y p95 32.85 ms desde el envío al worker hasta el marcador observado en un snapshot. Sondeo de 1 ms solicitado. |
| `cargo metadata --format-version 1 --filter-platform x86_64-pc-windows-msvc --locked --offline` | 0 | Revisión de licencias declaradas en el grafo filtrado. No aparecieron expresiones GPL, AGPL, MPL o BUSL ni paquetes de registro sin declaración SPDX en esa revisión. |
| `cargo audit`, `cargo deny check` | NOT TESTED | Binarios ausentes en esta iteración. La descarga aislada de los assets oficiales falló con HTTP 404 en la primera versión consultada y resolución DNS de `api.github.com` en los reintentos. |

El código y las pruebas están en `crates/ryftcode-{app,terminal}/` y `tests/fixtures/`. El workspace y sus versiones están en `Cargo.toml`, `Cargo.lock` y `rust-toolchain.toml`. Se incorporaron fuentes y avisos en `assets/fonts/`. El binario optimizado está en `target/release/ryftcode.exe` y su SHA-256 es `9EAFAD6AF08369663859ED06DE002B0F5EBF59E75624515E5382A70173467FF8`. En el host del spike se usó `.g0-local/cargo-local.ps1` para exponer compilador, enlazador, bibliotecas y fxc de forma temporal.

## Métricas Windows observadas

Arranques release del fixture con dos panes, RTX 3060 Laptop (DirectX, driver `610.88 r610_85`), Windows al 125 %. CPU medida por delta de tiempo de proceso durante 5 s y normalizada por los 20 procesadores lógicos. Los tiempos de arranque distinguen el primer callback GPUI y los marcadores completos en ambos grids. Los valores de RAM excluyen procesos hijos.

| Ejecución | Primer callback | Dos fixtures en grid | RAM privada / working set | CPU idle |
|---|---:|---:|---:|---:|
| release-1 | 535.3 ms | 866.4 ms | 121.18 / 73.92 MiB | 0.2493 % |
| release-2 | 435.4 ms | 803.2 ms | 118.48 / 68.29 MiB | 0.6551 % |
| final | 422.2 ms | 750.9 ms | 122.53 / 74.94 MiB | 0.2340 % |

Los PowerShell midieron 61.44–61.78 MiB privados y 79.84–80.42 MiB de working set por proceso en los dos primeros arranques. Los datos crudos están en `target/g0-evidence`. La memoria privada de la app quedó por encima del máximo exploratorio de 80 MiB.

La carga sin GPUI registró los 20 PowerShell listos en 1.006 s, los 20 marcadores en 1.776 s y la salida de los 20 en 2.056 s, con origen en inicio del test. La latencia mediana de entrada a snapshot fue 21.87 ms y el p95 32.85 ms en una sesión PowerShell. Los resultados están en `conpty-20.txt` y `pty-snapshot-latency.txt`. FPS, p95 tecla→presentación y memoria GPU por proceso **NOT TESTED** en esta iteración.

## Gates

| Gate | Estado |
|---|---|
| G0 | PENDING técnico histórico. GO CONDICIONADO administrativo para iniciar G1. |
| G1 | PENDING. Implementación y pruebas registradas arriba. |
| G2–G5 | NOT AUTHORIZED |
