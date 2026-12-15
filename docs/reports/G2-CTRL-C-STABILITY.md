# G2 — Estabilidad de Ctrl+C en PowerShell

**12 de diciembre de 2026.** La espera del prompt pasó 30 veces consecutivas en aislamiento y también en la suite. La causa del timeout histórico sigue sin confirmar. G1 y G2 conservan su aceptación técnica PENDING. [Resultados](evidence/g2-ctrl-c-stability/runs.txt).

## Instrumentación

Con `RYFTCODE_INPUT_TRACE`, cada sesión registra metadatos acotados en un archivo local nuevo. Los timestamps monotónicos se toman en el punto de emisión. La traza registra el evento del fixture, el resultado del encolado, la aceptación en el búfer, la escritura efectiva a la entrada de ConPTY, los conteos de salida, el primer prompt posterior observado en el grid, el envío de la comprobación, la observación de `BACK` y las transiciones de proceso. El escritor reporta conteos de bytes y ETX. La traza excluye el texto de la terminal y está limitada a 8192 registros con una cola de 256 entradas. [Cronología](evidence/g2-ctrl-c-stability/timeline.csv) · [Hashes del parche](evidence/g2-ctrl-c-stability/vendor-sha256.txt).

El fixture asigna un prompt numerado a su propia sesión de PowerShell. La corrida estándar espera el segundo prompt antes de enviar la comprobación. Tiene un plazo de cinco segundos y exige que el comando original se interrumpa y que el proceso acepte entrada, permanezca activo y cierre normalmente. El modo `RYFTCODE_TEST_CTRL_C_BASELINE=1` repite la espera de 250 ms con el mismo prompt de prueba. Se conservan los fallos originales. [Suite fallida de R2](../../target/g2-ui-r2-local/evidence/test-initial.log) · [Fallo aislado anterior](evidence/g2-ui-r3/ctrl-c-r2-repetitions.log).

## Resultados en Windows x64

| Prueba | Resultado |
|---|---|
| Espera del prompt, aislada, con traza | 30/30 consecutivas. Desde la escritura de ETX hasta observar el prompt transcurrieron entre 143,062 y 180,156 ms. |
| Comparación con 250 ms, aislada, con traza | 12/12. El prompt apareció antes de enviar la comprobación en todas. |
| Workspace completo con concurrencia habitual | 66 PASS, incluido Ctrl+C. |
| Regresiones optativas | 4 PASS. Dos VT, PowerShell 7 y 20 sesiones ConPTY. |
| Formato, check y Clippy estricto | Código 0 en las tres comprobaciones. |
| Auditorías offline | Código 0 en ambas. |

El binario de pruebas tiene SHA-256 `A2C3481B17430E6B9DF0F145FDF6510B554E5ECFC745B2AF87E04E571DA3418A`. Los registros incluyen el comando exacto y la salida de cada ejecución. [Comandos](evidence/g2-ctrl-c-stability/exit-codes.txt) · [Controles de Defender](evidence/g2-ctrl-c-stability/defender-preflight.log) · [Suite](evidence/g2-ctrl-c-stability/suite.log) · [Auditorías](evidence/g2-ctrl-c-stability/audits-exit.txt).

La muestra confirma ETX en la tubería, salida del hijo y recuperación del prompt para los éxitos observados. El fixture ejerce la entrada de sesión directamente y carece de foco GPUI. El fallo histórico carece de una traza equivalente, por lo que quedan abiertas la sincronización y las demás causas posibles. La prueba física de cancelación activa en Codex sigue pendiente.

## Aceptación restante

La validación visual requiere habilitar la apertura del release R3 identificado en su informe y completar los ocho escenarios. El contraste independiente de SEC-G1-001 sigue pendiente. La autorización de ese release cubrió su compilación. La estabilización se verificó con binarios de prueba. La compilación de un release nuevo con estos cambios queda pendiente de su autorización. [Informe R3](G2-UI-R3-REFINEMENT.md) · [Criterio de apertura](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).
