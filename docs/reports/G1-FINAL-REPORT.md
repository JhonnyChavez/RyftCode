# RyftCode — Informe de cierre de G1 Foundation

**Decisión técnica PENDING · Windows x64 · 10 de diciembre de 2026.**

Foundation ejecuta sesiones reales dentro de una ventana GPUI con pestañas, splits y directorios de trabajo configurables. Los controles de Cargo y las regresiones nativas pasan. La aprobación de G1 requiere resolver las pruebas físicas de compatibilidad transferidas de G0. [Registro de deuda](../technical-debt.md).

## Ronda de aceptación física

La corrida sobre el release refinado registra **1 caso físico PASS, 1 FAIL, 8 BLOCKED y 7 NOT TESTED**, con evidencias por ID. Pasaron el smoke GPUI y las pruebas nativas de ciclo de vida, búsqueda, selección y pegado y transporte VT/Codex. GPUI y Win32 confirmaron un cliente de 1800 × 1080 al 125 %. La aceptación física conserva PENDING y la excepción para G1-D05 a G1-D07 espera aprobación expresa. [Matriz y evidencias](G1-MANUAL-ACCEPTANCE.md#matriz-de-la-corrida).

## Estado por identificador

| ID | Resultado | Evidencia |
|---|---|---|
| G1-01 | PASS | ryftcode-core separa IDs, estado de proceso y estado de tarea. Las pruebas cubren identidad estable y exclusividad de la vista. |
| G1-02 | PASS | SessionManager crea, selecciona, renombra y supervisa sesiones. ConPTY valida el cwd en el worker. La integración comprobó eventos ordenados y salida real, y conserva cancelación, Job Objects y RAII. |
| G1-03 | PASS | GPUI nativo con DirectX acelerado al 100 %, tipografía de G0, tokens centrales, SVG originales y sidebar de 248 px en el valor inicial. |
| G1-04 | BLOCKED | Grid real, selección, pegado enmarcado, búsqueda literal en sesión activa y salto al final implementados. Quedan comprobaciones físicas de IME y TUI. |
| G1-05 | PASS | Pruebas de árbol y smoke GPUI con tres ConPTY, dos ejes de split, navegación, resize observado desde el hijo, maximización y reapertura sin respawn. |
| G1-06 | BLOCKED | El smoke preservó el PID al cerrar una vista. Las suites cubren cierre de procesos y OSC 52. Falta repetir los diálogos y la interacción física de TUI en el release. |
| G1-07 | BLOCKED | Suite nativa, auditorías y release aprobados. Los P0 de compatibilidad de G0 siguen abiertos. |

## Validaciones de Windows

| Verificación | Resultado | Evidencia |
|---|---|---|
| fmt, check, Clippy con -D warnings y build release locked | PASS | Código 0 de cada comando en target/g1-evidence/final/quality-exits.json. Se usaron cachés offline y el toolchain aislado de G0. |
| cargo test --workspace --locked --offline | PASS | 16 pruebas, incluye contrato de cwd, eventos ordenados, búsqueda literal y limpieza de descendientes. |
| Regresiones opt-in | PASS | PowerShell 7, carga de 20 ConPTY y latencia a snapshot pasaron. El cliente VT de 66 bytes y Codex instalado pasaron tres repeticiones consecutivas tras ajustar la comprobación de cierre local. |
| Smoke GPUI de Foundation | PASS | Tres sesiones, foco GPUI, cwd, separación de entrada y resize de PowerShell de 63→128 columnas. Se verificó reapertura con el mismo proceso, renombrado, reordenamiento y cierre final. |
| Codex CLI dentro del release G1 | PASS | Codex y PowerShell llegaron a sus marcadores de TUI en 777,9 ms desde el inicio de Rust. Ambos PID salieron. Log en `target/g1-evidence/final/codex-window`. |
| cargo audit y cargo deny | PASS | Salidas 0. RustSec cargó 1630 avisos para 599 crates del lock. 11 avisos de mantenimiento, sin vulnerabilidades reportadas en esta revisión. Licencias, fuentes, advisories y bans aprobados. |
| IME nativo | BLOCKED | G1-D01. El último diagnóstico solo encontró un perfil sin composición. La ronda del propietario aún no tiene observaciones. |
| DPI físico 100/125/150/200 % | BLOCKED | G1-D02. Se conserva la captura del refinamiento al 100 % y se verificaron geometría y render parcial al 125 %. Los cuatro recorridos físicos siguen incompletos. [Captura al 125 %](evidence/g1-acceptance/dpi-125.jpg). |
| Ratón y pegado físico desde la TUI | PASS | G1-D03. El propietario reportó PASS en los cuatro indicadores VT y confirmó selección con Shift y pegado en Bloc de notas. [Salida y confirmación](evidence/g1-acceptance/G1-MA-08-vt-owner.txt). |
| Cancelación de una respuesta activa de Codex en G1-UI | FAIL | El propietario interrumpió la generación con Ctrl+C y el compositor dejó de aceptar entrada. [Evidencia original](evidence/g1-acceptance/G1-MA-09-owner.txt). |
| Repetición de la cancelación activa en el release de diagnóstico | PASS | El propietario confirmó el protocolo y la traza corroboró la entrada posterior y la salida de Codex con código 0. El uso del binario sigue BLOCKED por cuarentena. [Repetición e incidente](G1-MA-09-BUGFIX.md). |
| Diálogos de cierre y procesos huérfanos en la ronda física | BLOCKED | G1-D11. Pasaron el smoke y el test de ciclo de vida. Falta accionar los diálogos reales de la terminal. |
| FPS y latencia tecla→presentación | BLOCKED | Sigue vigente el acceso denegado de ETW en G0. Sin cambio de privilegios ni de seguridad para obtener la medida. |

El release local está en `target/g1-final/release/ryftcode.exe`, SHA-256 `675C6BDAD65F672DBA90864EFBD81549C5019DD0E2E3693C4BAAAFB2F69D7793`. Los registros completos están en `target/g1-evidence/final`. Las dependencias externas permanecen fijadas. El lock añade únicamente ryftcode-core y el enlace interno de ryftcode.

La primera corrida opt-in sobre el release final registró un timeout después de Ctrl+C en Codex. Se corrigió la prueba para distinguir un snapshot temporalmente ocupado de un compositor vacío y se hizo esperar la aparición de `/exit` antes de confirmar con Enter. Se conservan `opt-in.txt` y `interaction-retry-1.txt` a `interaction-retry-3.txt`. Las tres repeticiones salieron con código 0. La prueba local de Codex usó la CLI instalada y transcurrió sin consultas al modelo.

Las dos capturas corresponden al release probado con 1440 × 900 píxeles de cliente, escala 100 % y NVIDIA RTX 3060 Laptop con DirectX por hardware. La captura vertical incluye tres sesiones activas y dos pestañas. La horizontal usa el fixture de regresión de G0 sobre el release de G1. [Split vertical](evidence/G1-vertical-100-percent.jpg) · [Split horizontal](evidence/G1-horizontal-100-percent.jpg).

## Reproducción

Desde la raíz del workspace, con MSVC x64, fxc y rc disponibles:

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
cargo audit
cargo deny --locked check
./tests/fixtures/g1-smoke.ps1 -ExePath target/release/ryftcode.exe -EvidenceDir target/g1-evidence/repro
```

En el host del proyecto se usó .g0-local/cargo-local.ps1 con un target alterno. Para comprobar físicamente G1, usar el menú New session, abrir un shell normal y un segundo con Split right o Split down. Comprobar `$PID` y `[Console]::WindowWidth` de cada vista antes y después de arrastrar el divisor. Cerrar una vista, reabrir desde la sidebar y comprobar el PID. Repetir con el cierre confirmado de sesión y el diálogo de ventana. [Protocolo físico heredado](G0-FINAL-REPORT.md#protocolo-de-reproducción-manual).

## Rendimiento y compromisos

El renderer conserva el snapshot cuando la revisión del terminal no cambia. Las operaciones de foco, tab y layout pueden redibujar chrome sin recapturar el grid. El snapshot se vuelve a intentar si el worker tiene el lock. Los títulos y estados de sesión se actualizan cuando cambia el proceso. El shaping por celda, el atlas de glifos y el presupuesto de scrollback se conservan. La búsqueda literal usa el worker de una sesión activa.

Las dos mediciones de 40 muestras PowerShell envío→snapshot en G1 produjeron p50/p95 de 16,31/31,63 ms y 10,59/16,68 ms. El informe de G0 registró 18,87/32,78 ms. La variación refleja corridas independientes del backend. La presentación queda fuera de esta medida y el ensayo carece de un control que aísle el efecto de la caché.

### Comparación de recursos con G0

Se usó el mismo colector, con Windows x64 al 100 %, DirectX en la RTX 3060 Laptop y hasta dos vistas visibles. Todas las sesiones de cada escenario devolvieron un comando de ida y vuelta y 360 líneas durante la carga. El controlador registró el cierre de cada escenario. La memoria y la CPU corresponden al PID de RyftCode en reposo. Los JSON conservan muestras separadas de los hijos.

| ConPTY | Privada G0 → G1, MiB | Working set G1, MiB | CPU G1, % host | GPU dedicada / compartida G1, MiB | HWND / terminal interactiva G1, ms |
|---:|---:|---:|---:|---:|---:|
| 0 | 86,91 → 89,04 | 60,11 | 0,2140 | 26,02 / 1,04 | 398,67 / — |
| 2 | 102,29 → 101,70 | 67,02 | 0,0971 | 26,02 / 1,17 | 426,46 / 995,54 |
| 4 | 115,11 → 114,68 | 72,15 | 0,1365 | 26,02 / 1,17 | 427,57 / 1061,19 |
| 8 | 140,05 → 141,21 | 82,40 | 0,0390 | 26,02 / 1,17 | 447,98 / 1267,82 |
| 20 | 257,65 → 218,50 | 111,23 | 0,0975 | 26,02 / 1,17 | 477,56 / 2043,34 |

El arranque interactivo a dos sesiones bajó de 1584,77 ms en la primera corrida final de G0 a 995,54 ms en la muestra de G1. La memoria privada sigue por encima de 80 MiB. A 20 sesiones, 218,50 MiB está dentro del rango observado en G0 de 215,33–257,65 MiB. Se conserva el perfil de memoria y gráficos como deuda técnica para separar los costes de fuente, grilla y rendering en una prueba repetida. [Muestras G1](evidence/G1-metrics.json) · [Muestras G0](evidence/G0-metrics.json).

[ADR-0002](../adr/0002-g1-foundation.md) · [Resultado técnico original de G0](G0-FINAL-REPORT.md).
