# RyftCode — Deuda técnica transferida a G1

G2 se inició administrativamente con G1 en PENDING. Los pendientes de G1 y SEC-G1-001 se conservan. Las verificaciones críticas de seguridad e interacción siguen siendo requisitos del gate MVP. [Autorización y alcance](adr/0003-g2-conditioned-start.md).

El propietario autorizó iniciar G1 con un GO CONDICIONADO. El resultado técnico original de G0 fue PENDING. [Matriz y evidencia de G0](reports/G0-FINAL-REPORT.md). P0 bloquea el gate G1. La excepción de optimización para G1-D05 a G1-D07 requiere aprobación expresa del propietario y justificación documentada.

| ID | Prioridad y estado | Riesgo | Criterio de resolución |
|---|---|---|---|
| G1-D01 | P0 · BLOCKED | IME envía preedición o posiciona mal candidatos | Con un perfil de composición, capturar preedición/candidatos en dos posiciones, cancelar y confirmar CJK en la ventana GPUI. Confirmar que el texto llega una vez y solo al panel enfocado. |
| G1-D02 | P0 · BLOCKED | Clipping y desalineación del cursor y de divisores | Completar el control al 100 % y los recorridos al 125 %, 150 % y 200 %. Probar cursor, resize, Unicode, selección y controles en cada escala. |
| G1-D03 | P0 · PASS | Ratón, selección y pegado físico pueden divergir del transporte probado | El propietario verificó el arrastre, la selección con Shift y los cuatro indicadores del cliente VT. [Evidencia](reports/evidence/g1-acceptance/G1-MA-08-vt-owner.txt). |
| G1-D04 | P0 · cerrado en aceptación funcional · PASS | El propietario completó la repetición con recuperación del compositor. La traza registró Ctrl+C, entrada posterior y salida con código 0. | Se conserva el FAIL de G1-UI y sigue bloqueado el uso del ejecutable en cuarentena. [Resultados e incidente](reports/G1-MA-09-BUGFIX.md). |
| G1-D05 | P1 · BLOCKED | FPS y tiempos de frame carecen de evidencia presentada | Ejecutar PresentMon con una cuenta que ya pueda recolectar ETW, guardar CSV y analizar FPS y p50/p95 por swap chain. La cuenta de G0 recibió acceso denegado. Sin elevar RyftCode ni cambiar seguridad. |
| G1-D06 | P1 · BLOCKED | El tiempo a snapshot no representa latencia a presentación | Con ETW autorizado, recoger al menos 20 muestras de solo teclado, publicar p50/p95, condiciones y CSV. |
| G1-D07 | P1 · OPEN | Privada en G0 supera el objetivo exploratorio | Repetir baseline y atribuir costes de runtime, histórico, snapshots, shaping y fuentes. Adoptar optimizaciones únicamente con mejora repetible y regresiones aprobadas. |
| G1-D08 | P2 · OPEN | Cadena transitiva de mantenimiento y futura incompatibilidad | Seguir los 11 avisos de G0, en especial async-std y proc-macro-error2. Validar una actualización candidata en Windows antes de tocar el grafo fijado. |
| G1-D09 | P2 · OPEN | El parche local de ConPTY puede divergir de upstream | Mantener procedencia, checksum y licencia. Antes de sustituirlo verificar RAII, Job Objects, propagación de salida, cierre y recursos de descendientes. [Parche](../vendor/alacritty_terminal/RYFTCODE-PATCH.md). |
| G1-D10 | P2 · OPEN | La búsqueda necesita una sesión activa | Mantener el grid final disponible para selección y scroll. Para buscar tras el cierre, añadir una tarea acotada que no conserve workers de ConPTY ni bloquee el hilo gráfico y probar navegación sobre el grid final. |
| G1-D11 | P0 · BLOCKED | Los diálogos de cierre y la terminación de sesiones ocultas requieren interacción real | Verificar en Windows la cancelación y confirmación de cierre individual y de ventana. Conservar los handles de dos shells y un descendiente temporal para comprobar su salida, según G1-MA-15 a G1-MA-17. |
| SEC-G1-001 | P0 · OPEN · bloquea el release | Los eventos de Defender confirman la cuarentena de dos ejecutables por `Trojan:Win32/Bearfoos.A!ml`. La línea base de fuentes y herramientas carece de trazabilidad completa. | Preservar la evidencia, registrar el resultado de un examen completo y verificar un candidato por hash en un entorno independiente antes de autorizar pruebas. [Informe y criterios](reports/SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo). |

**Validación de G2-01.** Las 28 pruebas de almacenamiento pasaron en la corrida Windows autorizada. Quedan pendientes la exclusión entre procesos reales, el round-trip del árbol máximo de core, el cierre durante la apertura de almacenamiento en GPUI, la validación del workspace y la revisión de un candidato de release conforme a SEC-G1-001. [Informe G2-01](reports/G2-01-STORAGE-REPORT.md#integración-final-preparada-en-código).

**Pendientes de G2.** Validar recuperación tras cierre normal, sondeo de versiones y terminación, launchers .cmd, perfiles, configuración de terminal y avisos de escritorio con Windows autorizado. Los launchers .cmd tienen soporte restringido a rutas locales absolutas sin espacios ni metacaracteres. Las CLI distribuidas sólo con un launcher fuera de esos límites necesitan un .exe compatible o una ampliación futura con pruebas de argumentos. La persistencia al cierre puede perder cambios de distribución desde el último cierre limpio si hay un fallo abrupto. [Matriz G2](reports/G2-FINAL-REPORT.md) · [Diseño](workspace-design.md).

## Casos de aceptación del propietario

| Deuda | Casos | Evidencia pendiente |
|---|---|---|
| G1-D01 | G1-MA-10 | Preedición, candidatos cerca del cursor, cancelación y confirmación única. |
| G1-D02 | G1-MA-11 a G1-MA-14 | Captura y dimensiones por escala. |
| G1-D03 | G1-MA-08 | Cerrada. El propietario confirmó los cuatro indicadores VT y la selección con Shift copiada a Bloc de notas. |
| G1-D04 | G1-MA-09 | Confirmación del propietario y traza de Ctrl+C, entrada posterior y salida de Codex. [Evidencia de la repetición](reports/evidence/g1-acceptance/G1-MA-09-retest-owner.txt). |
| G1-D11 | G1-MA-15 a G1-MA-17 | Diálogos, sesión oculta y salida de procesos originales. |

En la corrida del 10 de diciembre, Windows confirmó un solo monitor al 125 % y el perfil `en-US 0409:00020409`. Se registró geometría y una captura parcial del release al 125 %. Las regresiones VT/Codex y de cierre aprobaron su alcance automatizado. Los P0 físicos pendientes son G1-D01, G1-D02 y G1-D11. [Pendientes y matriz histórica](reports/G1-MANUAL-ACCEPTANCE.md#pendientes-para-la-próxima-corrida).

## Avisos de mantenimiento vigentes en la validación G0

| Paquete | Aviso |
|---|---|
| async-std 1.13.2 | RUSTSEC-2025-0052 |
| instant 0.1.13 | RUSTSEC-2024-0384 |
| paste 1.0.15 | RUSTSEC-2024-0436 |
| pin-utils 0.1.1 | RUSTSEC-2026-0441 |
| proc-macro-error2 2.0.1 | RUSTSEC-2026-0173 |
| rustls-pemfile 2.2.0 | RUSTSEC-2025-0134 |
| rustybuzz 0.20.1 | RUSTSEC-2026-0206 |
| ttf-parser 0.25.1 | RUSTSEC-2026-0192 |
| zbus_names 4.3.5 | RUSTSEC-2026-0371 |
| zvariant 5.15.1 | RUSTSEC-2026-0370 |
| zvariant_derive 5.15.1 | RUSTSEC-2026-0372 |

## Justificación de diferimiento

**Excepción de optimización pendiente de aprobación expresa.**

G1-D05 y G1-D06 requieren acceso autorizado a ETW y una prueba controlada. El colector de G0 permanece reproducible. G1-D07 es exploratorio y se beneficia de perfilar el workspace estabilizado. Se mantiene la validación de exactitud y funcionalidad como condición de aceptación.

Foundation evita volver a capturar el snapshot cuando la revisión del terminal permanece estable. Se conserva G1-D07 para atribuir memoria y CPU a shaping, atlas, scrollback y costes fijos de GPUI con evidencia por fase. El [informe G1](reports/G1-FINAL-REPORT.md) contiene las mediciones comparativas.

## Aceptación en vivo G3

G3 P0 mantiene pendiente la política efectiva de OpenCode 1.3.13 en Windows aislado. La vista presenta metadatos declarados y ofrece rechazo o cancelación. Habilitar Allow once requiere resolver y verificar el alcance efectivo con evidencia independiente. El contraste de SEC-G1-001 sigue bloqueando el candidato actual. [Matriz de permisos](reports/G3-OPENCODE-LIVE-INTEGRATION.md#matriz-de-política-efectiva).

Las regresiones Windows verifican drenaje simultáneo y terminación de un hijo de prueba. Quedan pendientes medir el uso de recursos y la respuesta de GPUI bajo carga, comprobar descendientes y handles del proveedor real, verificar Markdown y restauración en la aceptación en vivo y completar la selección directa de texto en bloques de código. [Validación G3](reports/G3-OPENCODE-LIVE-INTEGRATION.md).

El kit Windows verifica inventarios de fuentes e identidad de candidatos. Quedan pendientes la revisión y firma independiente del snapshot, dos builds contrastados, la política efectiva de los trece casos y un caso separado de enlace simbólico. El versionado de producto v0.3 y las versiones internas de Cargo se documentan sin cambiar el lockfile. [Evidencia y criterios](reports/G3-VALIDATION-UNBLOCK.md).

La revisión Git nativa incluye staged, untracked, eliminaciones, ediciones unstaged de texto sin conversión y conflictos reportados por Git. Sigue pendiente ampliar la cobertura de worktree con conversiones, admitir repositorios enlazados, presentar el diff de conflictos y realizar pruebas físicas de foco, selección y scroll. El visor selecciona líneas y navega a líneas con coincidencias. La selección por carácter, la navegación por ocurrencia dentro de una misma línea y la validación de directorios Windows bajo sustitución concurrente siguen pendientes. [Alcance y evidencia](reports/G3-NATIVE-CODE-REVIEW.md).

La interfaz G3 conserva la decoración de Windows. La barra integrada, el historial de navegación, las tabs internas de documentos y la aceptación de DPI, accesibilidad y foco quedan pendientes. Modelos, autenticación y métricas dependen de capacidades reales del proveedor. Open containing folder admite sólo directorios locales representables de forma inequívoca. [Backlog y pruebas](reports/G3-UI-UX-INTEGRATION.md).

## Aceptación del refinamiento G2-UI

La estabilización de Ctrl+C incorpora una traza optativa de escritura a ConPTY y una espera del prompt numerado. Hay 30 éxitos consecutivos en aislamiento y un éxito dentro de la suite. La causa de la intermitencia histórica sigue abierta y la cancelación física de Codex sigue pendiente. [Informe Ctrl+C](reports/G2-CTRL-C-STABILITY.md).

R3 conserva el fallo original de Ctrl+C y añade ocho repeticiones aisladas con el binario de pruebas de R2. Una agotó el tiempo de espera de `BACK`. Falta instrumentar la entrega de ETX y el momento en que PowerShell vuelve a aceptar comandos. Las estimaciones de layout R3 quedan pendientes de contrastar con DPI físico y capturas del candidato. [Resultados R3](reports/G2-UI-R3-REFINEMENT.md#evidencia).

R2 tiene pendientes la validación nativa de las doce combinaciones de pantalla y escala, el foco y la preedición del campo de nombre, el retorno desde selectores, la persistencia de navegación y la comparación de nueve capturas. El candidato anterior carece de captura de Home específica de su hash. [Matriz R2](reports/evidence/g2-ui-r2/README.md).

G2 conserva pendiente la investigación del recorte de la barra inferior. El diagnóstico registra la geometría del cliente y la barra. La aceptación debe correlacionar esos valores con imágenes en estado normal, maximizado, restaurado y después de resize, a cada DPI exigido. También queda pendiente medir arranque, memoria privada y CPU bajo la misma carga para ambos releases. [Informe G2-UI](reports/G2-UI-REFINEMENT.md).

## Intelligence Foundation

R1.1 conserva la validación física R5/Memory y el contraste independiente. La búsqueda de Memory filtra un ámbito exacto y el preview muestra la nota editada. Quedan pendientes un preview combinado con precedencia entre ámbitos y una vista de resolución de conflictos. El cierre durante escrituras ya espera confirmación de SQLite. [Auditoría y matriz](reports/G3-INTELLIGENCE-R2-INTEGRATION.md).

G3-I04 requiere verificar físicamente el flujo de Memory, incluidos foco, IME, retorno desde diálogo, conflictos y reapertura. La detección de secretos sigue siendo heurística. El borrado cubre registros y revisiones en la base activa. Copias y WAL requieren una política separada de retención. Los fingerprints, la evaluación y el presupuesto de Core son contratos locales. Un futuro emisor de grants exige diseño y validación de aislamiento en la fase autorizada. [Informe](reports/G3-INTELLIGENCE-FOUNDATION.md) · [ADR 0007](adr/0007-independent-intelligence.md).
