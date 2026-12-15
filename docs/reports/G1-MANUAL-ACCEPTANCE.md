# RyftCode — Aceptación manual de G1

**Gate PENDING · corrida del 10 de diciembre de 2026.** Se registró la evidencia automatizada y visual del release refinado. La matriz conserva por separado el estado de cada prueba física. [Informe G1](G1-FINAL-REPORT.md) · [Deuda técnica](../technical-debt.md).

## Pendientes para la próxima corrida

El examen completo de Defender está en curso según el propietario. Usa los pasos de lanzamiento cuando haya un candidato identificado por SHA-256 y autorizado para pruebas. Registra esa corrida por separado. [Incidente y criterio de desbloqueo](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).

| P0 | Evidencia que falta |
|---|---|
| G1-MA-10 · IME | Perfil de composición, candidatos junto al cursor en dos posiciones, cancelación sin envío y una confirmación de texto en el panel correcto. |
| G1-MA-11 a G1-MA-14 · DPI | Escala de Configuración y captura completa de RyftCode por cada valor. Anota las dimensiones antes y después del arrastre y el resultado de la selección. |
| G1-MA-15 · Cierre individual | Captura del diálogo y PID antes y después de cancelar. Resultado de confirmar y PID del panel vecino. |
| G1-MA-16 y G1-MA-17 · Cierre de ventana | Ejecuta ambos en la misma ventana. Registra los tres PID antes de ocultar una sesión, captura el diálogo y conserva el archivo con la salida de los tres procesos al confirmar. |

G1-MA-08 tiene PASS físico. G1-MA-09 tuvo PASS funcional en una repetición posterior y conserva su FAIL en el CSV histórico del release refinado. [Evidencia de la repetición](evidence/g1-acceptance/G1-MA-09-retest-owner.txt).

## Preparación

Abre una ventana **normal** de PowerShell 7 (`pwsh.exe`) y ejecuta:

```powershell
Set-Location -LiteralPath 'E:\TRABAJOS DEVS\RYFTCODE'
$run = & .\tests\fixtures\g1-manual-acceptance.ps1 -RefinedRelease
```

El script verifica el SHA-256 del release refinado, abre RyftCode y devuelve la carpeta de la corrida. Conserva esta ventana externa y la variable `$run`. Si prefieres abrir el release directamente, crea primero la carpeta con `-NoLaunch` y ejecuta el siguiente comando desde la raíz del proyecto:

```powershell
$run = & .\tests\fixtures\g1-manual-acceptance.ps1 -RefinedRelease -NoLaunch
Start-Process -FilePath (Resolve-Path -LiteralPath '.\target\g1-ui\release\ryftcode.exe') -WorkingDirectory (Get-Location).Path
```

Usa sesiones de prueba sin trabajo abierto. Los comandos de cada prueba se escriben **dentro de RyftCode**, salvo los pasos indicados como PowerShell externo. Haz los cambios de escalado manualmente y restaura el valor inicial después de la prueba. Usa un IME ya disponible en tu perfil.

Los nombres de las herramientas se muestran al dejar el puntero sobre su icono. La opción sin `-RefinedRelease` sigue disponible para documentar una reproducción en el release anterior. Mantén una corrida por binario.

## Cómo guardar un resultado

1. Guarda cada captura o nota de texto en `evidence` dentro de `$run`. Usa el ID en el nombre, por ejemplo `G1-MA-08-vt.png`. Para una captura, usa Win+Shift+S y guarda el recorte desde la aplicación Recortes. Omite cuentas, credenciales y datos de otros proyectos.
2. Registra la observación desde el PowerShell externo. Estos son ejemplos de sintaxis, con valores que debes sustituir por lo observado:

```powershell
& .\tests\fixtures\g1-manual-acceptance.ps1 -RunDirectory $run -TestId G1-MA-08 -Status PASS -Observed 'Los cuatro indicadores dieron PASS y confirmé la selección con Shift.' -Evidence 'G1-MA-08-vt.png','G1-MA-08-selection.txt'
& .\tests\fixtures\g1-manual-acceptance.ps1 -RunDirectory $run -TestId G1-MA-10 -Status BLOCKED -Observed 'Win+Espacio muestra solo el teclado inglés.'
Import-Csv -LiteralPath (Join-Path $run 'results.csv') | Format-Table Id,Status,Observed -Wrap
```

Marca **PASS** cuando el resultado coincide y tienes evidencia, **FAIL** cuando observas una diferencia, **BLOCKED** cuando un requisito impide la prueba y **NOT TESTED** cuando aún no la ejecutaste. Para **FAIL** guarda también la secuencia exacta y cualquier mensaje de error. El recolector guarda el resultado vigente en `results.csv`, las correcciones en `history.jsonl`, el entorno en `environment.json` y sus errores en `errors.log`. Adjunta la carpeta al devolver la ronda.

## Matriz de la corrida

El smoke nativo y las pruebas de búsqueda, selección y pegado, VT/Codex y ciclo de vida devolvieron código 0. Los estados de abajo corresponden al procedimiento físico completo. Windows Computer Use excluye automatizar aplicaciones de terminal y Codex CLI. El entorno se conservó con su escala e idioma existentes.

| ID | Caso | Resultado observado | Estado |
|---|---|---|---|
| G1-MA-01 | Sesiones, directorio, PID y foco | Smoke con cwd, PID independientes, foco GPUI y entrada aislada. | NOT TESTED |
| G1-MA-02 | Pestañas y reordenamiento | Galería con tres pestañas. El smoke ejercitó reordenamiento. | NOT TESTED |
| G1-MA-03 | Splits a la derecha y hacia abajo | Smoke con tres ConPTY y ambos ejes. | NOT TESTED |
| G1-MA-04 | Divisores, maximización y restauración | PowerShell pasó de 63 a 128 columnas al maximizar. Falta arrastre físico. | NOT TESTED |
| G1-MA-05 | Cerrar y reabrir vistas | El smoke ocultó y volvió a adjuntar la sesión original. | NOT TESTED |
| G1-MA-06 | Búsqueda en terminal | Búsqueda literal por ConPTY aprobada. Faltan los atajos y Jump to bottom en la ventana. | NOT TESTED |
| G1-MA-07 | Selección y portapapeles | Selección y pegado por ConPTY aprobados. Falta el recorrido con Bloc de notas. | NOT TESTED |
| G1-MA-08 | Cliente VT y bracketed paste **P0** | El propietario reportó PASS de pegado enmarcado, pulsación, arrastre y liberación. Confirmó que el texto seleccionado con Shift se copió a Bloc de notas. [Salida y confirmación](evidence/g1-acceptance/G1-MA-08-vt-owner.txt). | PASS |
| G1-MA-09 | Cancelar respuesta activa en Codex **P0** | El propietario canceló una respuesta activa con Ctrl+C y perdió la entrada al compositor. [Reporte del propietario](evidence/g1-acceptance/G1-MA-09-owner.txt). | FAIL |
| G1-MA-10 | IME nativo **P0** | Windows solo anuncia el teclado `en-US 0409:00020409`. Falta un perfil de composición. | BLOCKED |
| G1-MA-11 | DPI 100 % **P0** | Hay captura del mismo release al 100 %. El monitor de la corrida estaba al 125 %. [Captura de referencia](evidence/g1-ui/horizontal.jpg). | BLOCKED |
| G1-MA-12 | DPI 125 % **P0** | GPUI y Win32 midieron escala 1,25 y cliente 1800 × 1080. Se observan Unicode y foco. Faltan arrastre y selección físicos. [Captura al 125 %](evidence/g1-acceptance/dpi-125.jpg). | BLOCKED |
| G1-MA-13 | DPI 150 % **P0** | El único monitor consultado estaba al 125 %. | BLOCKED |
| G1-MA-14 | DPI 200 % **P0** | El único monitor consultado estaba al 125 %. | BLOCKED |
| G1-MA-15 | Diálogo de cierre individual **P0** | El test verificó terminación. Falta probar Cancel y Stop and close en el diálogo. | BLOCKED |
| G1-MA-16 | Diálogo de cierre de ventana **P0** | El fixture cerró sus sesiones. Faltan las dos ramas del diálogo real con una sesión oculta. | BLOCKED |
| G1-MA-17 | Procesos huérfanos tras el cierre **P0** | La regresión verificó la salida de descendientes, 95→95 handles y 0→0 workers. Falta observarlo después de confirmar el diálogo real. | BLOCKED |

La captura al 125 % mide 1442 × 882 y deja parcial la barra inferior. Una lectura independiente de DWM midió el marco visible en 1441,6 × 895,2 a 96 DPI. La imagen no cubre todo el alto del marco y la barra queda inconclusa en esta captura.

La corrida conserva el entorno, el CSV, las observaciones y los logs en `target/g1-evidence/manual/20261210-135652-c6d955b5`. Cada fila del CSV incluye la ruta a su evidencia. [Resultados de la corrida](../../target/g1-evidence/manual/20261210-135652-c6d955b5/results.csv).

## P0 de interacción y compatibilidad

### G1-MA-08 · Cliente VT y bracketed paste · G1-D03

1. En un panel PowerShell abierto en la raíz del proyecto ejecuta `python.exe -I .\tests\fixtures\native-vt-input.py --manual`. Si falta Python, registra BLOCKED. Espera `VT-INPUT-READY`.
2. En Bloc de notas escribe `日本語` como primera línea y `第二行` como segunda. Selecciona exactamente ambas líneas sin salto final y copia. En RyftCode pulsa Ctrl+Shift+V y confirma **Paste**.
3. Dentro del área de terminal, haz clic con el botón izquierdo, arrastra varias celdas y suelta sin pulsar Shift. Después mantén Shift mientras seleccionas `VT-INPUT-READY`, y usa Ctrl+Shift+C. Pega en un segundo documento de Bloc de notas.
4. Teclea físicamente `VT-END!` en el cliente VT. El marcador termina la prueba sin Enter. Si necesitas salir antes, pulsa Ctrl+C.

**Esperado.** `VT-BRACKETED PASS`, `VT-PRESS PASS`, `VT-DRAG PASS` y `VT-RELEASE PASS`. Bloc de notas recibe la selección hecha con Shift.  
**Evidencia.** Captura de los cuatro indicadores y captura o nota del texto copiado.

### G1-MA-09 · Codex CLI y Ctrl+C durante una respuesta · G1-D04

El release G1-UI registró FAIL. La repetición posterior con el release de diagnóstico registró **PASS funcional** por confirmación del propietario y traza local. El uso de ese ejecutable está **BLOCKED** por cuarentena. Los pasos siguientes describen la corrida original. [Evidencia de la repetición](evidence/g1-acceptance/G1-MA-09-retest-owner.txt) · [Incidente](G1-MA-09-BUGFIX.md).

1. En PowerShell externo, desde la raíz, abre la variante de prueba del mismo release:

   ```powershell
   $codex = (Get-Command codex.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
   & '.\target\g1-ui\release\ryftcode.exe' --g0-codex $codex
   ```

2. En el panel derecho ejecuta `$PID` y anótalo. En el izquierdo, con tu cuenta ya conectada y si autorizas esa consulta, envía manualmente `Escribe 150 líneas numeradas, una por línea, con el texto RyftCode G1. No uses herramientas ni archivos.`
3. Mientras el resultado está generándose pulsa **Ctrl+C una vez**. Espera a recuperar el compositor. Si la respuesta terminó antes de pulsar, repite con una salida más larga dentro de lo que autorices. Si la CLI, cuenta o consulta no está disponible, registra BLOCKED.
4. Escribe `/exit` y pulsa Enter en Codex. Vuelve al panel derecho y ejecuta `$PID` de nuevo.

**Esperado.** El streaming se interrumpe, vuelve el compositor y Codex puede salir limpiamente. El PowerShell vecino sigue activo con el mismo PID.  
**Evidencia.** Captura o vídeo breve de respuesta activa y cancelación, y PID vecino antes y después. Oculta información de cuenta.

### G1-MA-10 · IME nativo · G1-D01

1. Abre dos paneles. En el izquierdo ejecuta `$imeText = Read-Host 'G1-IME'`. Deja el derecho en su prompt. Con Win+Espacio, selecciona un IME de composición disponible. Para el IME japonés, usa modo hiragana.
2. Teclea `nihongo`, pulsa Espacio para abrir candidatos y captura la preedición. Pulsa Esc hasta que desaparezcan candidatos y preedición. Comprueba que el texto no quedó en el prompt ni en el otro panel.
3. Repite, elige `日本語` y pulsa Enter para confirmar una vez. Comprueba el texto en línea antes de enviar con otro Enter, si hace falta. Verifica con `$imeText -ceq '日本語'`.
4. Repite con el cursor cerca del borde inferior, por ejemplo después de imprimir `1..60` en un panel bajo. Revisa la posición de candidatos respecto al cursor activo.

**Esperado.** Preedición y candidatos se sitúan junto al cursor. Esc cancela sin envío y el texto confirmado llega una sola vez al panel enfocado. La comparación devuelve `True`.  
**Evidencia.** Captura de candidatos en ambas posiciones, de la cancelación y de la comparación. Anota el IME y su modo. Si solo hay teclado sin composición, registra BLOCKED.

### G1-MA-11 a G1-MA-14 · DPI · G1-D02

Ejecuta el procedimiento completo para cada valor. El 100 % es el control de esta ronda. Anota el monitor y el valor inicial.

| ID | Escala seleccionada | Nombres sugeridos en evidence |
|---|---:|---|
| G1-MA-11 | 100 % | `G1-MA-11-scale.png`, `G1-MA-11-app.png` |
| G1-MA-12 | 125 % | `G1-MA-12-scale.png`, `G1-MA-12-app.png` |
| G1-MA-13 | 150 % | `G1-MA-13-scale.png`, `G1-MA-13-app.png` |
| G1-MA-14 | 200 % | `G1-MA-14-scale.png`, `G1-MA-14-app.png` |

1. Cierra las sesiones de prueba. En **Configuración → Sistema → Pantalla**, selecciona el monitor y la escala de la fila. Captura la escala. Reabre el release y colócalo en ese monitor.
2. Abre dos paneles. En uno ejecuta `'漢字 café ☺'; [Console]::WindowWidth; [Console]::WindowHeight`. Arrastra el borde de ventana o el divisor, vuelve a ejecutar las tres expresiones y compara el ancho o alto.
3. Verifica que la barra inferior, el foco, el cursor, los controles y el texto CJK siguen visibles. Selecciona con el ratón y copia a Bloc de notas para comprobar que la selección corresponde a las celdas señaladas. Captura RyftCode con los tamaños visibles. Restaura la escala original tras terminar las cuatro filas.

**Esperado en cada ID.** Los controles caben, las dimensiones cambian en el eje redimensionado y el cursor y la selección coinciden con la cuadrícula.  
**Evidencia por ID.** Captura de Configuración, captura de RyftCode y observación con tamaños antes y después. Si la escala no está disponible, documenta el monitor y marca BLOCKED para esa fila.

## P0 de cierre y procesos

### G1-MA-15 · Diálogo de cierre individual

1. Crea dos sesiones y ejecuta `$PID` en ambas. Anota los PID.
2. En la barra lateral, abre **…** junto a la primera sesión y elige **Close session**. En **Stop and close session?** pulsa **Cancel**. Repite `$PID` en esa sesión.
3. Repite **… → Close session** y elige **Stop and close**. Espera a que desaparezca su fila. En la otra sesión vuelve a ejecutar `$PID`.

**Esperado.** Cancel conserva la sesión y el PID. Confirmar retira solo esa sesión y la otra responde con su PID original.  
**Evidencia.** Captura del diálogo y nota o capturas con ambos PID y el resultado de las dos opciones.

### G1-MA-16 · Diálogo de cierre de ventana

1. Crea dos sesiones visibles y completa la preparación de G1-MA-17 para registrar los tres procesos. Después oculta una sesión con **Close pane** y verifica que siga activa en la barra lateral.
2. Pulsa la **× de la ventana**. En **Close RyftCode?** pulsa **Cancel**. Comprueba que la ventana sigue abierta y que una sesión visible acepta `$PID`.
3. Pulsa otra vez la **× de la ventana** y elige **Stop sessions and close**. Completa la comprobación externa de G1-MA-17.

**Esperado.** Cancel conserva la ventana y las sesiones. Confirmar cierra la ventana y termina las sesiones visibles y ocultas.  
**Evidencia.** Captura del diálogo y de la fila oculta antes de confirmar, con referencia al archivo de procesos de G1-MA-17.

### G1-MA-17 · Sin procesos huérfanos

1. Con las dos sesiones de G1-MA-16 a la vista, ejecuta lo siguiente en la que vas a ocultar. Anota el PID del shell y el del descendiente temporal:

   ```powershell
   $PID
   $shellExe = (Get-Process -Id $PID -ErrorAction Stop).Path
   (Start-Process -FilePath $shellExe -ArgumentList '-NoProfile','-Command','Start-Sleep -Seconds 180' -WindowStyle Hidden -PassThru).Id
   ```

2. Anota el PID del segundo shell con `$PID`. En PowerShell externo, **antes de confirmar el cierre**, reemplaza los tres números de ejemplo y conserva sus handles:

   ```powershell
   $watched = @(Get-Process -Id 1234,2345,3456 -ErrorAction Stop | ForEach-Object {
       $null = $_.Handle
       [pscustomobject]@{ PID = $_.Id; Name = $_.ProcessName; Process = $_ }
   })
   ```

3. Comprueba en ese PowerShell que `@($watched | Where-Object { $_.Process.HasExited }).Count` devuelve `0`. Completa **Stop sessions and close** de G1-MA-16 y, sin demorar, ejecuta este comando en el mismo PowerShell externo:

   ```powershell
   $watched | ForEach-Object {
       [pscustomobject]@{ PID = $_.PID; Name = $_.Name; Exited = $_.Process.WaitForExit(3000) }
   } | Tee-Object -FilePath (Join-Path $run 'evidence/G1-MA-17-processes.txt')
   ```

**Esperado.** Los dos shells y el descendiente original devuelven `Exited = True` antes de que venza su espera de 180 s. Si alguno sigue vivo, registra FAIL con su PID. Si el descendiente salió por tiempo antes de confirmar, repite el caso.  
**Evidencia.** Archivo `G1-MA-17-processes.txt`, tres PID originales y opción de cierre usada.

## Verificaciones funcionales de referencia

### G1-MA-01 · Crear sesiones, directorio, PID y foco

1. Pulsa **New session**, escribe `G1-uno` en **Session name**, selecciona la raíz del proyecto en **Working directory**, deja **Executable** vacío y pulsa **Create**. Ejecuta `$PID; (Get-Location).ProviderPath; 'G1-UNO'`.
2. Crea `G1-dos` y ejecuta `$PID; 'G1-DOS'`. Alterna con Ctrl+Tab. Regresa a la primera sesión y vuelve a verificar el PID.

**Esperado.** Dos PID distintos y estables, directorio elegido en la primera sesión y cada marcador únicamente en su terminal.  
**Evidencia.** Capturas o nota con directorio, ambos PID y marcadores.

### G1-MA-02 · Pestañas y reordenamiento

1. Pulsa **+** en la barra de pestañas. Su tooltip dice **New tab (Ctrl+Shift+T)**. Crea `G1-tab`, ejecuta `$PID` y anótalo.
2. Con esa pestaña activa pulsa Ctrl+Alt+PageUp y luego Ctrl+Alt+PageDown para moverla. Selecciona otra pestaña y vuelve con Ctrl+Tab o haciendo clic.

**Esperado.** Cambia el orden, la vista de cada pestaña conserva su salida y el PID de `G1-tab` sigue siendo el mismo.  
**Evidencia.** Capturas del orden antes y después, con el PID original.

### G1-MA-03 · Split horizontal y vertical

1. Selecciona una pestaña que tenga un panel. Pulsa **Split right**, crea `G1-derecha` y ejecuta `$PID; 'DERECHA'`.
2. Mantén seleccionado ese panel, pulsa **Split down**, crea `G1-abajo` y ejecuta `$PID; 'ABAJO'`. Vuelve al panel original y comprueba su PID.

**Esperado.** El primer split coloca el panel a la derecha y el segundo debajo del panel seleccionado. Hay tres PID distintos.  
**Evidencia.** Captura con los tres paneles y nota con sus PID.

### G1-MA-04 · Redimensionar, maximizar y restaurar

1. En un panel dividido ejecuta `$PID; [Console]::WindowWidth; [Console]::WindowHeight`. Mueve con el ratón el divisor vertical y el horizontal, si están presentes. Repite el comando.
2. Haz clic en un panel, pulsa **Maximize pane** y repite el comando. Pulsa **Restore pane** y vuelve a medir.

**Esperado.** Cambian las dimensiones en el eje ajustado. Se muestra un solo panel al maximizar y vuelven los splits al restaurar. El PID permanece.  
**Evidencia.** Capturas o números de ancho y alto antes, después y al restaurar, con el mismo PID.

### G1-MA-05 · Cerrar y volver a abrir una vista

1. Ejecuta `$PID; 'G1-VISTA'` en un panel. Pulsa **Close pane** en la barra superior.
2. En la barra lateral selecciona esa sesión, que debe seguir activa. Repite `$PID`.

**Esperado.** La vista desaparece, la sesión permanece en la barra lateral y se reabre con el mismo PID y el marcador anterior.  
**Evidencia.** Captura de la fila oculta y comparación de PID.

### G1-MA-06 · Buscar dentro de la terminal

1. En un shell activo ejecuta `1..150 | ForEach-Object { 'G1-SEARCH-{0:D3}' -f $_ }`.
2. Pulsa Ctrl+Shift+F y escribe `G1-SEARCH-01`. Pulsa Enter para avanzar y Shift+Enter para retroceder. Pulsa Esc para salir de la búsqueda.
3. Si estás en el historial, pulsa **Jump to bottom** y verifica que reaparece el prompt.

**Esperado.** La búsqueda navega entre resultados de la salida y el salto vuelve al final.  
**Evidencia.** Captura de una coincidencia en el historial y del final.

### G1-MA-07 · Selección y portapapeles

1. Ejecuta `'G1-COPY-A'; 'G1-COPY-B'`. Selecciona ambas líneas de salida con el ratón, pulsa Ctrl+Shift+C y pégalas en Bloc de notas.
2. Copia desde Bloc de notas las dos líneas de comandos inocuos `'G1-PASTE-A'` y `'G1-PASTE-B'`. Pulsa Ctrl+Shift+V en RyftCode y prueba primero **Cancel**, luego repite y acepta **Paste**. Observa el contenido pegado antes de pulsar Enter, si PowerShell requiere confirmarlo.

**Esperado.** Se copian las dos líneas correctas. Cancel no introduce texto y Paste lo entrega al panel enfocado.  
**Evidencia.** Captura o texto copiado, y captura del diálogo de pegado con la observación de las dos opciones.

## Entrega de la ronda

Entrega `results.csv`, `environment.json` y los archivos enlazados en `evidence`. Agrega `history.jsonl` si corriges un resultado y `errors.log` si se generó. Indica por separado si apruebas diferir G1-D05, G1-D06 y G1-D07. El equipo actualiza el informe y la decisión solo con observaciones reales.
