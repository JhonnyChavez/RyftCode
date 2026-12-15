# G2 — Aceptación manual en Windows x64

**PENDING general · 13 de 13 capturas PASS.** Corrida local con el hash autorizado por el propietario y con Defender activo. Los casos incompletos conservan los subpasos observados en la matriz. [Criterio de seguridad](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).

| Roadmap | Caso | Resultado esperado y evidencia | Estado |
|---|---|---|---|
| G2-01 | Verificar mediante fixtures una raíz de prueba, un segundo escritor, ajustes guardados y reapertura. Hacer smoke del arranque y cierre nativos. | Pruebas de escritor independiente y persistencia aprobadas. La ventana conservó preferencias y registros al reabrir. | PASS |
| G2-02 | Abrir dos carpetas de prueba, una con espacios y Unicode. Repetir una ruta, renombrar, archivar, reabrir y quitar un registro. | Se reconocen duplicados cuando se puede comprobar identidad. El disco conserva las carpetas y su contenido. Captura y comparación de rutas. | NOT TESTED |
| G2-03 | Crear pestañas y splits, mover divisores, cambiar selección y sidebar. Cerrar y reabrir. | La corrida controlada recuperó dos pestañas y la proporción del split con cero procesos hijos. | PASS |
| G2-04 | Actualizar detección y probar un ejecutable ausente y uno inválido. | Estados acordes con cada caso, con versión o desconocida. Evidencia de descubrimiento y fallo sin datos de cuenta. | NOT TESTED |
| G2-05 | Crear un shell y una CLI autorizada desde New session, en distintos paneles. | Dos procesos por ConPTY, con argumentos y directorios correctos, entrada aislada y estado real. Registrar PID y errores observados. | NOT TESTED |
| G2-06 | Buscar por texto y alternar filtros con sesiones en distintos estados. | Coincidencias y estados de proceso verificables por panel. Capturas de filtros y grupos. | NOT TESTED |
| G2-07 | Cerrar un proceso, archivarlo y restaurar su registro. | Restore view conservó los metadatos con el panel detenido y vacío de historial. | PASS |
| G2-08 | Editar preferencias y un perfil, reiniciar y ejecutar acciones de la paleta con flechas, Enter y Escape. | Persisten valores válidos. Ctrl+Shift+P abre la paleta y se mantienen las confirmaciones. Capturas antes/después. | NOT TESTED |
| G2-09 | Validar escala, foco, diálogos, portapapeles, errores y notificaciones. | Evidencia física por escala y error real. Estados de tarea `Unknown` cuando sólo hay PTY. Incorporar los P0 heredados de G1. | NOT TESTED |
| G2-10 | Repetir el recorrido con dos proyectos y varios procesos, restaurar y comprobar cierre. | Regresiones G0/G1, métricas comparables y aprobación técnica y de seguridad del candidato. | NOT TESTED |

Guardar lo observado junto al estado real `PASS`, `FAIL`, `BLOCKED` o `NOT TESTED`. Excluir credenciales, prompts y datos de otros proyectos de la evidencia.

## Recorrido de Native Agent Workspace

| Caso | Pasos y evidencia | Observado | Estado |
|---|---|---|---|
| G2-MA-Home | Arrancar el candidato en una raíz de prueba. Capturar Home y verificar que la app abre sin shells ni CLI hijos. Seleccionar Projects y colapsar/expandir sidebar. | Pendiente | NOT TESTED |
| G2-MA-Projects | Abrir dos carpetas de prueba, una con espacios y Unicode. Abrir un alias de la segunda, buscarla, renombrarla, archivarla y restaurarla. Probar cancelar y confirmar Remove. Mostrar que el archivo de control sigue en disco. | Pendiente | NOT TESTED |
| G2-MA-Parallel | Seleccionar un proyecto y abrir Parallel terminals. Ejecutar un marcador distinto y consultar PID en cada PowerShell. Volver a Home y regresar a la pestaña. Confirmar los mismos PID y que el marcador no apareció en el panel vecino. | Pendiente | NOT TESTED |
| G2-MA-Restore | Cerrar por el diálogo normal y reabrir. Capturar árbol, selección y estado de procesos. | Dos pestañas y un split con proporción guardada. Las vistas reaparecieron detenidas y el nuevo proceso no tenía hijos. El árbol anidado tiene cobertura automatizada. | PASS |
| G2-MA-Providers | Capturar el listado de ejecutables. Para una CLI autorizada, cancelar primero el diálogo de lanzamiento y luego aceptar. Verificar la ruta y el cwd informados y una PTY del proveedor con una terminal vecina independiente. | Pendiente | NOT TESTED |
| G2-MA-Palette | Pulsar Ctrl+Shift+P, escribir `sidebar`, recorrer resultados con flechas, abrir Sidebar settings con Enter y cambiar el ancho a 300. Cerrar, reabrir y comprobar ancho y visibilidad. Repetir con Escape y confirmar que no se ejecuta ninguna acción. | Pendiente | NOT TESTED |
| G2-MA-Archive | Terminar un shell de una carpeta de prueba, cerrar su vista y archivar desde el menú de la sesión. Buscar el registro, recuperar una vista detenida y comprobar que el original sigue archivado. Cancelar y confirmar la eliminación del registro y verificar la carpeta. | Pendiente | NOT TESTED |
| G2-MA-Profiles | Guardar un perfil para PowerShell o un agente autorizado. Cerrar y volver a abrir. Elegir el perfil y verificar título, proveedor y directorio activo. Confirmar que el perfil contiene sólo etiqueta y proveedor. | Pendiente | NOT TESTED |

En el recorrido físico incluir DPI 100 %, 125 %, 150 % y 200 %, IME, portapapeles, resize, foco y cancelación. Registrar por separado la evidencia del host, los procesos hijos y la aplicación.

## Preparación de la corrida

Esta matriz distingue la corrida histórica de 28 pruebas de almacenamiento, la verificación del workspace y la corrida visual posterior del hash autorizado. Los casos físicos pendientes conservan su estado en cada sección.

Para completar el contraste de SEC-G1-001, prepara el checkout inventariado en un Windows x64 independiente con Defender activo y una cuenta estándar. Reconstruye con el toolchain oficial, analiza el PE, escanéalo y compara el resultado con la compilación local. Documenta las diferencias si las hay. [Criterios completos](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).

1. En el Windows x64 autorizado, conserva la ruta del checkout revisado, la identificación de la revisión de fuentes, versión de Windows, herramienta Rust y resultado del análisis de Defender. Registra también los resultados de las auditorías y el SHA-256 del candidato. Utiliza una cuenta estándar.
2. Desde PowerShell, sitúate en la raíz del checkout revisado. Para el build release con el destino explícito del incidente, ejecuta lo siguiente sólo después de que el análisis haya autorizado el hash:

   ```powershell
   Set-Location -LiteralPath '<ruta absoluta del checkout revisado>'
   Get-FileHash -LiteralPath '.\target\x86_64-pc-windows-msvc\release\ryftcode.exe' -Algorithm SHA256
   & '.\target\x86_64-pc-windows-msvc\release\ryftcode.exe'
   ```

   La primera ruta es un campo que debe sustituirse por la ruta real del checkout autorizado. Si se usó un directorio de salida distinto, registra y usa la ruta absoluta del ejecutable evaluado. Si el hash no coincide, detén esta corrida y conserva el dato.
3. Crea manualmente dos carpetas temporales de prueba, una con espacios y caracteres Unicode en su nombre. Coloca en cada una un archivo de texto de control sin contenido sensible. Mantén sus rutas para la prueba de proyectos.
4. Crea en el checkout la carpeta `docs/reports/evidence/g2-workspace/` para esta corrida. Guarda una captura por escenario de la galería y notas de texto para los resultados que no puedan verse en una captura. Si existe una corrida anterior, conserva sus archivos usando una subcarpeta identificada por fecha y hash.
5. Para cada caso registra fecha, hash, pasos efectivamente realizados, resultado observado y nombres de evidencias. Usa **PASS** únicamente cuando el resultado esperado se haya observado, **FAIL** ante una discrepancia, **BLOCKED** si falta una condición y **NOT TESTED** mientras esté pendiente.

El release local identificado y escaneado está en `E:\TRABAJOS DEVS\RYFTCODE\target\g2-final-local\release-build\x86_64-pc-windows-msvc\release\ryftcode.exe`, SHA-256 `35058BAE2966B99682FC15F3EAF79A22F0F6528616ECDBAFD2CC7A6DB4075285`. Si ese mismo hash queda habilitado según SEC-G1-001, el comando de PowerShell para esta ruta es:

```powershell
& 'E:\TRABAJOS DEVS\RYFTCODE\target\g2-final-local\release-build\x86_64-pc-windows-msvc\release\ryftcode.exe'
```

Pasaron 56 pruebas del workspace y cuatro fixtures optativos, incluida la exclusión entre procesos y el transporte VT. El propietario autorizó ejecutar este hash en el equipo habitual con Defender activo. Esta autorización cubrió la corrida visual local. El contraste independiente y el cierre de SEC-G1-001 siguen pendientes. [Informe final](G2-FINAL-REPORT.md).

## Galería visual

Las 13 capturas se guardaron en JPEG desde la ventana del release. La primera sesión se capturó a 1442 × 882 y la repetición a 1442 × 932. La escala de Windows no se midió en esta corrida. En la primera serie se ve parcialmente recortada la barra inferior. Las capturas no validan la matriz de DPI.

### Resultados observados fuera de la galería

| Caso | Resultado | Estado |
|---|---|---|
| Proyectos | Se registraron dos carpetas ficticias, una con Unicode. Proyecto Álamo apareció en Archived y volvió a Active al restaurar. Ambos archivos de control permanecieron. Renombrar, deduplicar y eliminar por UI quedaron sin repetir. | PASS para alta, archivo y restauración |
| Split, restauración y cierre | Cuatro PowerShell reales. Maximización, restauración y drag del divisor observados. Se canceló y se confirmó el cierre. Ninguno de los ocho PID iniciales permaneció. En el primer reingreso observado se encontraron dos vistas ocultas y ninguna pestaña, sin evidencia continua de esa transición. La repetición controlada confirmó dos pestañas, proporción de split 0.42355007 y cero procesos hijos al reabrir. | PASS en la repetición controlada |
| Paleta y preferencias | Ctrl+Shift+P, filtro, flechas y Enter. Se confirmó la persistencia de Azeret Mono, 16 px y 500 líneas, y se abrió una sesión nueva de prueba con esa configuración. | PASS |
| Perfil | Se guardó y renombró Perfil G2 Faro. Su apertura mostró PowerShell 7.7.0 en el directorio del proyecto. SQLite conservó el proveedor y el nombre. | PASS |
| Archive | Stop, cierre de vista y archivo. Restore view recuperó metadatos con cero procesos activos y conservó el registro original. La eliminación confirmada quedó pendiente. | PASS para archivo y restauración |
| Codex CLI real con Ctrl+C, IME físico y DPI 100/125/150/200 % | Pendientes las interacciones físicas. Los fixtures de transporte proporcionan evidencia separada. | NOT TESTED |
| Notificación de escritorio, sondeo de versión y launcher .cmd real | Pendientes en esta corrida del release. | NOT TESTED |

[Procesos antes del cierre](evidence/g2-workspace/processes-before-close.json) · [Procesos después del cierre](evidence/g2-workspace/processes-after-close.json) · [Persistencia](evidence/g2-workspace/restore-persisted.json) · [Procesos tras reabrir](evidence/g2-workspace/restore-processes.json) · [Comprobación final](evidence/g2-workspace/final-ui-checks.json).

| ID | Archivo en `docs/reports/evidence/g2-workspace/` | Preparación de la captura | Observado | Estado |
|---|---|---|---|---|
| G2-VIS-01 | [01-home.jpg](evidence/g2-workspace/01-home.jpg) | Abre el candidato con almacenamiento de prueba nuevo y captura Home antes de crear sesiones. | Home visible antes de crear terminales. Contador en cero. | PASS |
| G2-VIS-02 | [02-activity-bar.jpg](evidence/g2-workspace/02-activity-bar.jpg) | Muestra la Activity Bar y sus accesos. | Barra vertical nativa visible con accesos a Home, proyectos, terminales, archivo y preferencias. | PASS |
| G2-VIS-03 | [03-sidebar-expanded.jpg](evidence/g2-workspace/03-sidebar-expanded.jpg) | Expande la sidebar y muestra las sesiones. | Sidebar expandida con sesiones agrupadas en Proyecto Faro. | PASS |
| G2-VIS-04 | [04-sidebar-collapsed.jpg](evidence/g2-workspace/04-sidebar-collapsed.jpg) | Pulsa Ctrl+Shift+E para ocultar la sidebar. | Sidebar oculta. La Activity Bar y Home permanecen visibles. | PASS |
| G2-VIS-05 | [05-project-manager.jpg](evidence/g2-workspace/05-project-manager.jpg) | Abre Projects y muestra las dos carpetas de prueba registradas. | Proyecto Faro y Proyecto Álamo registrados desde el selector nativo. | PASS |
| G2-VIS-06 | [06-new-session.jpg](evidence/g2-workspace/06-new-session.jpg) | Abre New session y captura sus campos antes de crearla. | Formulario New session visible con directorio de prueba y ejecutable predeterminado. | PASS |
| G2-VIS-07 | [07-providers.jpg](evidence/g2-workspace/07-providers.jpg) | Muestra la lista de shells y agentes detectados en Home, sin datos de cuenta. | Catálogo detectado. Gemini CLI se muestra como ausente. | PASS |
| G2-VIS-08 | [08-two-horizontal.jpg](evidence/g2-workspace/08-two-horizontal.jpg) | Abre Parallel terminals y captura los dos paneles lado a lado. | Dos PowerShell reales, lado a lado, listos en Proyecto Faro. | PASS |
| G2-VIS-09 | [09-four-parallel.jpg](evidence/g2-workspace/09-four-parallel.jpg) | Desde los dos paneles, crea dos splits adicionales si el espacio lo permite. Si el layout no lo permite, registra BLOCKED y la razón. | Cuatro PowerShell reales en la cuadrícula 2 × 2. | PASS |
| G2-VIS-10 | [10-restored-workspace.jpg](evidence/g2-workspace/10-restored-workspace.jpg) | Cierra normalmente con varias pestañas y splits, vuelve a abrir y muestra las vistas restauradas. | Dos pestañas recuperadas. Split asimétrico, dos vistas detenidas y cero procesos activos. | PASS |
| G2-VIS-11 | [11-settings.jpg](evidence/g2-workspace/11-settings.jpg) | Abre la paleta con Ctrl+Shift+P y selecciona Terminal settings. | Azeret Mono, 16 px y 500 líneas. Valores confirmados posteriormente en TOML. | PASS |
| G2-VIS-12 | [12-command-palette.jpg](evidence/g2-workspace/12-command-palette.jpg) | Abre Ctrl+Shift+P y muestra los resultados filtrados. | Filtro settings aplicado. Navegación con flechas y Enter observada. | PASS |
| G2-VIS-13 | [13-archive.jpg](evidence/g2-workspace/13-archive.jpg) | Muestra Session archive con una sesión de prueba archivada. | Metadatos de una sesión detenida visibles en Session archive. | PASS |

## Procedimiento físico detallado

Cada caso requiere una ejecución con el candidato identificado. Las capturas de la galería pueden acompañar varios casos si muestran claramente el resultado.

### G2-MA-01 · Inicio, proyectos y persistencia

1. Abre RyftCode según el comando de preparación y confirma que Home aparece. En el Administrador de tareas revisa los procesos hijos de RyftCode antes de iniciar terminales.
2. Selecciona **Projects**, pulsa **Open folder** y registra la primera carpeta de prueba. Repite con la carpeta Unicode. Selecciona cada proyecto y comprueba que la ruta mostrada corresponde al directorio elegido.
3. Abre de nuevo la misma carpeta mediante una ruta equivalente. Busca parte de su nombre con **Find**. Renómbrala, pulsa **Archive**, abre **Archived** y pulsa **Restore**.
4. Pulsa **Remove**, cancela el diálogo y comprueba que el registro permanece. Repite y confirma. Abre la carpeta con el Explorador de Windows y comprueba que su archivo de control sigue presente.
5. Cierra y vuelve a abrir RyftCode. Comprueba que el proyecto conservado sigue en el registro. La validación del segundo escritor, rollback y drenado requiere además las pruebas automatizadas G2-01 y el smoke GPUI del candidato.

**Esperado.** Home no crea shells o agentes automáticamente. La carpeta repetida se reconoce y las acciones modifican el registro local. El archivo de control permanece en disco. La reapertura conserva el proyecto registrado.

**Observado:** Home inicial, dos proyectos registrados y conservados, archivo y restauración de Proyecto Álamo. Ambos archivos de control siguen presentes. **Pendiente:** deduplicación, renombre y eliminación por UI. **Evidencia:** G2-VIS-01, G2-VIS-05 y comprobación final.

### G2-MA-02 · Sesiones, foco, pestañas y layout

1. Selecciona un proyecto y pulsa **Parallel terminals**. En el primer panel PowerShell ejecuta `$PID; 'PANEL-IZQUIERDO'`. En el segundo ejecuta `$PID; 'PANEL-DERECHO'`. Anota ambos PID.
2. Escribe `'SOLO-IZQUIERDO'` en el primer panel y `'SOLO-DERECHO'` en el segundo. Comprueba que cada marcador aparece sólo en el panel elegido.
3. Selecciona un panel, usa **Split down** y crea una sesión. Usa **Split right** para añadir otra si hay espacio. Arrastra cada divisor, maximiza un panel con **Maximize pane** y restáuralo con **Restore pane**.
4. Abre otra pestaña con **New session**, cambia entre pestañas con Ctrl+Tab y Ctrl+Shift+Tab, y reordénalas con Ctrl+Alt+PageUp o Ctrl+Alt+PageDown. Usa **Move pane to tab** cuando haya un split.
5. Vuelve a Home, regresa a las pestañas y consulta `$PID` en los dos paneles originales. Confirma que conservan sus PID. Cierra una vista con Ctrl+Shift+W y vuelve a seleccionarla desde la lista de sesiones.
6. Con varias pestañas y proporciones distintas, captura el layout, cierra la ventana mediante el diálogo normal y vuelve a abrir. Selecciona las pestañas recuperadas y observa los paneles detenidos.

**Esperado.** Hay procesos independientes y entrada aislada. El resize, la maximización y la navegación conservan las sesiones. Al reabrir se recuperan árbol, proporciones y selección sin iniciar procesos automáticamente.

**Observado:** cuatro PowerShell en paralelo, drag, maximizar y restaurar, cierre y reapertura con las vistas detenidas. **Pendiente:** escribir los marcadores en la ventana y recorrer todos los atajos de pestañas. **Evidencia:** G2-VIS-08 a G2-VIS-10 y registros de PID.

### G2-MA-03 · Proveedores, perfiles y paleta

1. En Home pulsa **Refresh** y captura la lista. Comprueba que un proveedor instalado se ofrece para abrir y uno ausente se indica como no disponible. Si existe un ejecutable inválido preparado para la prueba, registra el estado que muestra y el error al intentar usarlo.
2. Si la ejecución de la CLI está autorizada, pulsa **Check version**, cancela una vez y confirma en el segundo intento. Anota el resultado. Prueba el caso .cmd con un launcher revisado cuya ruta absoluta no contenga espacios ni metacaracteres.
3. Pulsa **Open terminal** para un agente autorizado. Revisa ejecutable y directorio, cancela y comprueba que no se creó una sesión. Repite para abrir la TUI por PTY. Guarda un perfil con **+**, renómbralo, cierra y reabre. Comprueba el nombre, proveedor y directorio al abrirlo.
4. Pulsa Ctrl+Shift+P, escribe `sidebar`, usa las flechas y Enter para abrir **Sidebar settings**, cambia el ancho a 300 y guarda. Cierra y reabre para comprobar persistencia. Abre de nuevo la paleta y pulsa Esc para cancelar.
5. Abre Ctrl+Shift+P → **Terminal settings**. Introduce **Azeret Mono**, tamaño **16** y scrollback **500**, y guarda. Abre una terminal nueva y comprueba que usa el tamaño elegido. Cierra y reabre para comprobar los valores guardados. Si JetBrains Mono ya está instalado, repite con esa fuente. Prueba valores fuera de 8–32 y 0–200000 y comprueba que se rechazan.

**Esperado.** La detección distingue disponibilidad y no afirma autenticación. La confirmación controla el inicio del agente. El perfil y las preferencias sobreviven al reinicio. Los cambios de terminal se aplican a sesiones nuevas tras confirmarse el guardado.

**Observado:** catálogo con Gemini ausente, perfil renombrado y PowerShell 7.7.0 en Proyecto Faro, paleta filtrada y preferencias en TOML. **Pendiente:** sondeo, Codex autenticado, .cmd real y cambio de ancho después de reiniciar. **Evidencia:** G2-VIS-06, G2-VIS-07, G2-VIS-11, G2-VIS-12 y comprobación final.

### G2-MA-04 · Archivo y notificaciones

1. En una terminal de prueba ejecuta `exit 0`. Cierra su vista con Ctrl+Shift+W. En la lista de sesiones abre **Session actions** y elige **Archive session**.
2. Abre **Session archive**, busca el título con **Find** y pulsa **Restore view**. Comprueba que la vista recuperada está detenida. Regresa al archivo y comprueba que el registro original sigue allí.
3. Pulsa **Delete record**, cancela y verifica que permanece. Repite y confirma. Comprueba que desaparece el registro y que la carpeta del proyecto sigue intacta.
4. Ejecuta `exit 7` en otra terminal y observa el aviso local. Habilita la preferencia en Ctrl+Shift+P → **Toggle desktop notifications**. En una terminal PowerShell nueva, ejecuta `Start-Sleep -Seconds 3; exit 7` y pasa a otra ventana antes de que termine. Registra el aviso de Windows o la condición que impidió observarlo. Desactiva la preferencia y repite. Registra si el aviso sigue visible dentro de RyftCode. Mantén las preferencias globales de Windows.

**Esperado.** El archivo conserva metadatos de sesiones terminadas y restaura una vista detenida. Los avisos describen estados y códigos observados del proceso.

**Observado:** Stop, archivo y restauración sin proceso. El aviso local indicó que PowerShell se detuvo. **Pendiente:** búsqueda, eliminación confirmada, salida 7 y avisos de escritorio. **Evidencia:** G2-VIS-13 y comprobación final.

### G2-MA-05 · Regresiones físicas de G1

1. Repite **G1-MA-08** con `tests/fixtures/native-vt-input.py --manual`, copia y pega las dos líneas indicadas en el protocolo G1, y comprueba bracketed paste, pulsación, arrastre y liberación.
2. Si el proveedor y la consulta están autorizados, inicia Codex CLI, solicita una respuesta suficientemente larga, pulsa Ctrl+C durante la generación y escribe una instrucción posterior. Comprueba que el panel vecino mantiene su PID. Anota BLOCKED si la consulta no está autorizada o el proveedor no está disponible.
3. Repite **G1-MA-10** con un IME de composición disponible. Captura candidatos junto al cursor en dos posiciones, cancela una composición y confirma otra una sola vez.
4. Ejecuta **G1-MA-11 a G1-MA-14** al 100 %, 125 %, 150 % y 200 %. En cada escala revisa resize, cursor, caracteres Unicode, selección y portapapeles. Cambia cada escala manualmente y restablece la escala original al terminar.
5. Ejecuta **G1-MA-15 a G1-MA-17**. Cancela y confirma el diálogo de cierre de sesión y el de ventana con una sesión oculta. Comprueba después que terminaron los PID propios registrados.

**Esperado.** Los casos VT y teclado conservan el comportamiento verificado en G1. IME, DPI y diálogos cumplen sus criterios físicos. El cierre confirmado termina los procesos propios observados.

**Observado:** cancelación y confirmación del cierre de ventana, con los PID de la corrida terminados. Los fixtures VT tienen evidencia automatizada separada. **Pendiente:** Ctrl+C en Codex real, IME físico, clipboard y las cuatro escalas. La habilidad de control de Windows prohíbe automatizar comandos dentro de terminal o el cliente Codex. [Aceptación G1](G1-MANUAL-ACCEPTANCE.md).

## Repetición para G2-UI

Los resultados anteriores corresponden al hash del release previo. El candidato G2-UI ya compiló y cuenta con un examen local sin amenazas detectadas. Las pruebas físicas requieren completar el contraste independiente de SEC-G1-001. [Identidad y seguridad del candidato](G2-UI-REFINEMENT.md#identidad-y-seguridad-del-candidato).

| Caso | Pasos y evidencia | Observado | Estado |
|---|---|---|---|
| G2-UI-01 | Repetir las 13 escenas de la galería del release anterior con proyectos de prueba. Añadir selector abierto, árbol, tabs y menús de proyecto y sesión. | Pendiente del release nuevo | BLOCKED |
| G2-UI-02 | Abrir dos directorios con espacios y Unicode. Crear por nombre una sesión en cada destino disponible. Abrir Custom CLI con un directorio distinto. Verificar cwd y PID por sesión, estado del proceso y aislamiento de entrada. | Pendiente | NOT TESTED |
| G2-UI-03 | Reabrir un layout con sesiones guardadas y comprobar que no hay hijos. Verificar los metadatos visibles. Cancelar y aceptar New PowerShell here y comprobar que sólo la aceptación crea un PID nuevo. Cerrar una vista. Probar Archive donde aparezca. | Pendiente | NOT TESTED |
| G2-UI-04 | Usar Tab, flechas, Enter, Escape y ratón en Home, menús, paleta y Settings. Probar un valor inválido y reiniciar para verificar persistencia de un valor válido. Repetir las regresiones físicas heredadas. | Pendiente | NOT TESTED |
| G2-UI-05 | Con `RYFTCODE_WINDOW_GEOMETRY=1`, capturar la ventana pequeña, normal, maximizada y restaurada. Redimensionar por ambos ejes. Repetir al 100 %, 125 %, 150 % y 200 %. Guardar cada captura completa con sus dimensiones y el renglón de geometría correspondiente. | Pendiente | NOT TESTED |
| G2-UI-06 | Medir ambos releases con el mismo proyecto de prueba, perfil, escala, número de sesiones y ventana de observación. Registrar arranque, CPU en reposo y memoria privada por PID. | Pendiente | NOT TESTED |

[Galería y registros G2-UI](evidence/g2-ui/README.md).
