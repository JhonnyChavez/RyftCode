# G1-MA-09 · Pérdida de entrada después de Ctrl+C

> **Uso del binario BLOCKED por cuarentena de Microsoft Defender.** El Historial de protección muestra nivel **Grave**, categoría **Caballo de Troya** y estado **Quarantined** para `target/g1-ma09/release/ryftcode.exe`. Mantén el archivo en cuarentena. Las instrucciones de lanzamiento se conservan para cuando se resuelva la alerta. [Captura del propietario](evidence/g1-acceptance/G1-MA-09-defender-quarantine.png).

La captura del 10 de diciembre de 2026 muestra el evento a las 12:07, el detalle a las 12:08 y el PID `4288` entre los elementos afectados. Los eventos de Defender identifican `Trojan:Win32/Bearfoos.A!ml` (`2147731250`) y confirman la cuarentena del release y de una copia de caché. El SHA-256 que consta abajo corresponde al build anterior a la alerta. La evidencia disponible no permite confirmar ejecución de comandos ajenos ni determinar si fue un falso positivo. [Informe SEC-G1-001](SEC-G1-001-INCIDENT-REPORT.md).

**10 de diciembre de 2026 · PASS funcional en la repetición · gate G1 PENDING.** El propietario confirmó que completó el protocolo con éxito. La traza registra tres Ctrl+C, confirmaciones de texto tras la última interrupción y la salida con código 0 del mismo proceso. Se conserva el FAIL original de G1-UI. La cuarentena mantiene bloqueado el uso del binario de diagnóstico. [Repetición del propietario](evidence/g1-acceptance/G1-MA-09-retest-owner.txt) · [FAIL original](evidence/g1-acceptance/G1-MA-09-owner.txt).

## Investigación

- `Pane::key` recibe Ctrl+C si el panel tiene foco y cursa `Command::Input([0x03])`. El texto imprimible se entrega por el manejador de texto de GPUI mediante `WM_CHAR` o confirmación IME, con su propia comprobación de foco. El estado de búsqueda desvía el texto al campo de búsqueda. El enrutador del workspace carece de un atajo Ctrl+C. La revisión del código no identifica una transición de foco al cursar ETX.
- El buzón acotado y el `Poller` entregan el comando al worker de la sesión. El writer conserva el desplazamiento de escritura parcial y el lector alimenta el parser de Alacritty. Ctrl+C comparte ese trayecto con el texto y es independiente de `stop`, `TerminateProcess` y los Job Objects. Una sesión que termina deja de aceptar entrada. Los snapshots se invalidan por cambios de entrada, salida y proceso y el render usa una lectura no bloqueante.
- La regresión local verifica los bytes recibidos por un hijo real, su PID y la salida del compositor de prueba. Incluye entrada normal, dos ciclos de tarea activa en pantalla alternativa con cursor de aplicación, ETX exacto, vuelta al compositor con texto UTF-8, aislamiento y cierre. Pasó sobre el transporte original antes de instrumentarlo y en el release nuevo. El fixture no reproduce el estado de una generación del proveedor en Codex.
- La CLI local identificada es `0.147.0`. En esa versión se reportó un interbloqueo del app-server en Windows Terminal y un bloqueo tras Ctrl+C al salir de `/btw` en Linux. El mantenedor atribuyó el primero a la interacción entre una cola interna y una petición que la TUI esperaba y registró una corrección en 0.162.1. Es una hipótesis para G1-MA-09. La secuencia exacta del propietario y la configuración del proveedor no se han comparado en Windows Terminal. [Incidencia de Codex #36750](https://github.com/openai/codex/issues/36750).

**Causa raíz del FAIL original sin confirmar.** El comportamiento de Ctrl+C se conservó y el fallo no reapareció en la repetición que confirmó el propietario.

## Release de diagnóstico

- Ejecutable `target/g1-ma09/release/ryftcode.exe` para Windows x64. SHA-256 `0423AD7592D5D072BEAB65E38CCCC3A91015C29AB92D3BA87902A542EA66B7A2`. El release G1-UI y el Cargo.lock conservan sus SHA-256 anteriores. [Hashes](../../target/g1-ma09-evidence/sha256.txt).
- Con `RYFTCODE_INPUT_TRACE`, el release escribe un archivo nuevo con etapas GPUI, foco, estado de búsqueda, conteos de bytes, PID y estado del proceso, y bits de modo Alacritty. El buzón de diagnóstico es no bloqueante, con límite de 256 registros pendientes y 8192 registros por archivo. Los registros se pueden descartar bajo carga. El archivo contiene metadatos y queda en el equipo hasta que el propietario decida compartirlo.
- `gpui-ctrl-c` y `gpui-text-commit` muestran si se alcanzó el manejador del panel. `mailbox` indica el resultado del encolado, y `pipe-buffer` cuántos bytes aceptó el búfer del writer de Alacritty. La aceptación en ese búfer por sí sola no demuestra entrega a Codex. En el fixture la entrega se verifica con la salida producida por el hijo. `output` muestra actividad y modos, y `process` refleja el ciclo de vida observado del proceso de sesión.

## Repetición física

Protocolo conservado como referencia de la corrida. El ejecutable permanece en cuarentena.

En PowerShell 7, desde la raíz del proyecto, abre el release con la CLI instalada y su configuración actual:

```powershell
$codex = (Get-Command codex.exe -CommandType Application -ErrorAction Stop | Select-Object -First 1).Source
$trace = Join-Path (Get-Location).Path ('target\g1-ma09-evidence\owner-' + (Get-Date -Format 'yyyyMMdd-HHmmss') + '.txt')
Start-Process -FilePath '.\target\g1-ma09\release\ryftcode.exe' -ArgumentList '--g0-codex', ('"{0}"' -f $codex) -Environment @{ RYFTCODE_INPUT_TRACE = $trace }
$trace
```

1. En PowerShell del panel derecho ejecuta `$PID` y anótalo. En el izquierdo envía una consulta inocua que permita cancelar durante la generación. Usa la cuenta y el modelo que ya están configurados.
2. Pulsa **Ctrl+C una vez** mientras Codex sigue generando. Sin cambiar de foco, escribe `prueba G1 segunda entrada` y comprueba si aparece en el compositor. Captura el compositor en ese estado. Si aparece, envía el texto como segundo turno autorizado; repite la cancelación durante ese turno si sigue activo, y comprueba que puedes escribir `/exit` y cerrar la CLI. Si un turno termina antes de cancelar, ese intento queda sin verificar.
3. Vuelve al panel derecho, ejecuta `$PID` y comprueba que coincide. Entrega la captura, el archivo `owner-*.txt`, los dos PID del panel derecho y si `/exit` cerró Codex. Si el compositor falló, indica también si el estado de la sesión Codex seguía mostrando un PID.

Si el fallo reaparece, la comparación pendiente se puede hacer en Windows Terminal desde la misma raíz con el mismo ejecutable y opciones. Repite la misma consulta y cancelación, y registra si vuelve a admitir texto. Conserva la misma configuración del proveedor.

```powershell
& $codex -c 'check_for_update_on_startup=false' --sandbox read-only --ask-for-approval never --no-alt-screen
```

## Resultados

| Caso | Estado | Evidencia |
|---|---|---|
| G1-MA-09 físico sobre G1-UI | FAIL | [Reporte del propietario](evidence/g1-acceptance/G1-MA-09-owner.txt). |
| VT real: entrada previa y posterior, ETX, mismo hijo, compositor, dos interrupciones, panel vecino y salida | PASS | [Pruebas opt-in](../../target/g1-ma09-evidence/opt-in-retry.txt). El cliente recibió tres borradores exactos. |
| `fmt`, `check`, `clippy -D warnings`, pruebas del workspace y build release con lockfile | PASS | [Códigos estáticos](../../target/g1-ma09-evidence/static-exits.txt) · [17 pruebas ordinarias](../../target/g1-ma09-evidence/test.txt) · [Build](../../target/g1-ma09-evidence/build-release.txt). |
| Cinco opt-in locales en Windows, incluido PowerShell 7 | PASS | [Corrida final](../../target/g1-ma09-evidence/opt-in-retry.txt). El primer intento de la suite falló por omitir `RYFTCODE_G0_PWSH`; se repitió con el ejecutable configurado. |
| Smoke GPUI visible con traza, foco, resize y teardown | PASS | [Smoke visible](../../target/g1-ma09-evidence/smoke-visible.txt). PowerShell pasó de 63 a 128 columnas. El intento inicial con ventana oculta registró 63→63 y `pass=false`. |
| Traza local durante regresión y smoke | PASS | [Artefactos de diagnóstico](../../target/g1-ma09-evidence). El fixture registró dos interrupciones y salida 0. |
| `cargo audit` y `cargo deny check` offline | PASS | [Códigos de auditoría](../../target/g1-ma09-evidence/audit-exits.txt). Se mantienen 11 avisos de mantenimiento y el aviso de futura incompatibilidad de `proc-macro-error2`. |
| Comparación con Windows Terminal y mismo proveedor | NOT TESTED | Pendiente de prueba física del propietario. |
| Aceptación de Codex con generación activa en release de diagnóstico | PASS | Confirmación del propietario y traza del foco, la entrada tras Ctrl+C y la salida con código 0. [Evidencia](evidence/g1-acceptance/G1-MA-09-retest-owner.txt). |
| Disponibilidad y uso del binario de diagnóstico | BLOCKED | Microsoft Defender puso el ejecutable en cuarentena con nivel Grave. [Captura](evidence/g1-acceptance/G1-MA-09-defender-quarantine.png). |
