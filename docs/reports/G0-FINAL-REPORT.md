# RyftCode — Informe final de G0

**Decisión técnica: PENDING · Windows x64 · 9 de diciembre de 2026**

El release abrió Codex CLI y PowerShell en dos paneles ConPTY de la ventana GPUI y verificó el cierre de ambos. La prueba de carga completó 360 líneas por sesión con 2, 4, 8 y 20 sesiones. Se midieron arranque, CPU, RAM y memoria GPU por PID. El gate sigue pendiente de composición IME, interacción física con VT y Codex, evidencia por escala y presentación ETW. [Captura del release al 100 %](evidence/G0-100-percent.jpg) · [ADR](../adr/0001-g0-stack-windows.md).

**Cierre administrativo posterior.** El propietario autorizó **GO CONDICIONADO para iniciar G1**. La decisión técnica original **PENDING**, sus resultados y los estados de la matriz se conservan. [Deuda transferida](../technical-debt.md).

## Estado por tarea

| ID | Resultado | Evidencia |
|---|---|---|
| G0-01 | PASS | Windows x64 10.0.26300.9974, Intel Core i7‑12700H, 20 procesadores lógicos, NVIDIA RTX 3060 Laptop y PowerShell 5.1 y 7.7. |
| G0-02 | PASS | Rust 1.100.1 MSVC, GPUI 0.2.2 y Alacritty 0.26.0 con parche local limitado a Windows TTY. El workspace resuelve un solo GPUI. |
| G0-03 | PASS | Cargo.lock, comprobaciones en MSVC x64 y binario release. |
| G0-04 | PASS | Ventana nativa y DirectX por hardware. Inter y Azeret Mono cargadas. Statusbar completa en la captura vigente al 100 %. |
| G0-05 | PASS | Dos ConPTY reales, entrada y salida aisladas, PowerShell 5.1/7, resize desde PowerShell, ANSI, truecolor y Unicode fragmentado. |
| G0-06 | PASS | Cambio de panel y copiado y pegado confirmados por el propietario. Selección multilínea vía API y pegado en un hijo real aprobados. |
| G0-07 | BLOCKED | Cliente VT y Codex aprobaron sus pruebas de transporte. Quedan IME, ratón y pegado desde la TUI, DPI por escala y las comprobaciones físicas de Codex. |
| G0-08 | PASS | Fallo parcial, ambos órdenes de arranque, salida normal e inesperada, Stop, Force quit, caída de la sesión por `Drop`, carga, señales de salida y limpieza de workers y handles en el escenario probado. |
| G0-09 | BLOCKED | Cargo y auditorías aprobados. Arranque, RAM, CPU, latencia a snapshot, memoria GPU por PID y carga hasta 20 ConPTY medidos. PresentMon no pudo iniciar la traza ETW en esta cuenta. |
| G0-10 | BLOCKED | Decisión PENDING. G0-07 y G0-09 tienen comprobaciones obligatorias pendientes. |

## Controles ejecutados

| Verificación | Resultado | Alcance |
|---|---|---|
| `cargo fmt --all -- --check` | PASS | Workspace |
| `cargo check --workspace --all-targets --locked --offline` | PASS | Windows x64 |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | PASS | Windows x64 |
| `cargo test --workspace --locked --offline` | PASS | 13 pruebas ordinarias. Los dos opt-in de interacción se ejecutaron por separado y pasaron. |
| `cargo build --workspace --release --locked --offline` | PASS | Binario vigente en `target/g0-final/release/ryftcode.exe` |
| Cambio de panel y atajos | PASS | Cambio de panel confirmado por el propietario. Clasificación de atajos en pruebas Rust y ETX en un hijo ConPTY. |
| Selección multilínea y pegado | PASS | Selección de Alacritty en un proceso terminado y dos líneas pegadas a PowerShell real. La codificación bracketed se comprueba en unidad. |
| Portapapeles nativo | PASS | El propietario confirmó el copiado y pegado en la ventana. |
| Ratón SGR y bracketed paste por ConPTY | PASS | Un cliente Python de consola activó DECSET 1002/1006/2004. Recibió 66 bytes exactos, entre ellos dos líneas japonesas con delimitadores y reportes de pulsación, arrastre y liberación. La prueba usa el codificador de ratón del panel desde coordenadas de celda. |
| Commit y cancelación de composición | PASS | La unidad confirma que la entrada comprometida se codifica en UTF-8, la preedición se limpia y una cancelación vacía no escribe a la PTY. |
| IME en ventana GPUI | BLOCKED | Único perfil activo `en-US 0409:00020409`. Quedan preedición visible, confirmación, cancelación y posición de candidatos con un IME de composición. |
| Ratón y selección físicos y bracketed paste desde la TUI | NOT TESTED | La prueba de transporte empieza en el codificador. El cliente VT incluye un modo manual con resultados separados para pegado, pulsación, arrastre y liberación. |
| DPI 100 % | PASS | Para geometría registrada y render inicial. `scale=1`, viewport de 1440 × 900 unidades lógicas, cliente Win32 de 1440 × 900 píxeles físicos. Imagen exterior de 1442 × 932. Se ven barra inferior, cursores, CJK, emoji y dibujo de caja. |
| DPI 125 %, 150 % y 200 % | NOT TESTED | El propietario confirmó el escalado en general. Falta una evidencia independiente por escala, incluido el 125 % conservado en el roadmap. |
| Cierre de ventana con sesiones activas | PASS | El smoke cerró ambos PowerShell y comprobó sus handles con Windows antes de aprobar la salida. El diálogo de confirmación normal queda en la matriz manual. |
| Dos fallos parciales y árbol de procesos | PASS | Un archivo existente con extensión `.exe` supera el preflight y falla en `CreateProcessW`. Se repitió 12 veces y se probó a ambos lados mientras el otro shell arrancaba. En las cuatro rutas de terminación se comprobaron los handles del shell y de un descendiente. |
| Codex CLI instalado y autenticado | PASS | `codex-cli 0.147.0`. `codex login status` terminó con salida 0. |
| Codex CLI interactivo por ConPTY | PASS | TUI real, texto UTF-8 sin enviar al modelo, flecha e inserción, aislamiento frente a PowerShell y entrada después de resize. Ctrl+C cambió la interfaz local y `/exit` salió con código 0. |
| Codex CLI en ventana GPUI al 100 % | PASS | Smoke de dos paneles con procesos reales. GPUI registró DirectX por hardware, Codex y PowerShell llegaron a sus marcadores en 911,4 ms desde la entrada de Rust y el smoke comprobó la salida de ambos PID. |
| Codex CLI, interacción física y cancelación de respuesta activa | NOT TESTED | Quedan inspección del scrollback con salida suficiente, navegación y cambio de foco desde la ventana, y Ctrl+C durante una respuesta del proveedor. |
| FPS y tiempos de frame presentados | BLOCKED | PresentMon 2.6.1 salió con código 6 al iniciar la sesión ETW. |
| Tecla → presentación, p50 y p95 | BLOCKED | Se necesita acceso a ETW y una muestra de teclado sin ratón. |
| Memoria GPU por PID | PASS | PDH informó memoria dedicada y compartida en los cinco escenarios. |
| Agregación de CSV PresentMon | PASS | Una muestra sintética de control prueba los filtros de PID, descarte de frames, intervalos y percentiles. La traza real conserva su estado BLOCKED. |

El proceso de pruebas conservó 95 handles antes y después. La primera versión de la regresión falló con 6→7 hilos totales. La versión final comprobó por nombre que una sesión viva tiene tres workers propios y que quedan cero al terminar. El conteo global siguió en 6→7, con 0→0 workers de sesión. El registro vigente es `target/g0-evidence/completion/cargo-test.txt`.

## Seguridad y dependencias

| Verificación | Resultado | Evidencia |
|---|---|---|
| DNS y HTTPS | PASS | En el sandbox, `curl` devolvió 6/HTTP 000 para los cuatro hosts. Fuera de ese aislamiento, `api.github.com` y `index.crates.io/config.json` devolvieron HTTP 200. La raíz de `static.crates.io` devolvió 404 sobre HTTPS, y la caché local permitió resolver y construir el workspace offline. WinHTTP reportó conexión directa. No se detectaron variables de proxy ni configuración Cargo en las rutas revisadas. |
| `cargo audit` 0.23.0 | PASS | Salida 0. RustSec `94bf588e60c2b4779286058de56a44d65725d6ec`, 1630 avisos cargados, sin vulnerabilidades reportadas y 11 avisos de mantenimiento en el lockfile. |
| `cargo deny check` 0.22.3 | PASS | `advisories ok, bans ok, licenses ok, sources ok`. El primer intento rechazó la dependencia local sin versión explícita. El manifiesto fija ahora `ryftcode-terminal = 0.1.0`. Se conservan avisos de versiones duplicadas. |
| Supervisión Win32 | PASS | Handles RAII y asignación atómica de un Job Object con `KILL_ON_JOB_CLOSE`. El cierre drena la salida que necesita ConPTY y une los hilos de I/O. Los procesos creados fuera del árbol por servicios o brokers requieren pruebas específicas. |

Las descargas de los auditores se verificaron con SHA‑256 y quedaron en `.g0-local/quality`. No se cambiaron DNS, TLS, seguridad ni configuración global. La auditoría identifica dependencias transitivas sin mantenimiento, entre ellas `async-std` y `proc-macro-error2`. Este último también genera un aviso de compatibilidad futura de Rust. Los avisos completos están en `target/g0-evidence/completion/cargo-audit.txt` y `cargo-deny.txt`. El [parche de Alacritty](../../vendor/alacritty_terminal/RYFTCODE-PATCH.md) conserva licencia, revisión y checksum originales.

| Dependencia | Aviso de mantenimiento |
|---|---|
| `async-std 1.13.2` | RUSTSEC-2025-0052 |
| `instant 0.1.13` | RUSTSEC-2024-0384 |
| `paste 1.0.15` | RUSTSEC-2024-0436 |
| `pin-utils 0.1.1` | RUSTSEC-2026-0441 |
| `proc-macro-error2 2.0.1` | RUSTSEC-2026-0173 |
| `rustls-pemfile 2.2.0` | RUSTSEC-2025-0134 |
| `rustybuzz 0.20.1` | RUSTSEC-2026-0206 |
| `ttf-parser 0.25.1` | RUSTSEC-2026-0192 |
| `zbus_names 4.3.5` | RUSTSEC-2026-0371 |
| `zvariant 5.15.1` | RUSTSEC-2026-0370 |
| `zvariant_derive 5.15.1` | RUSTSEC-2026-0372 |

`async-std` llega desde `gpui → gpui_http_client → zed-async-tar`. La corrección corresponde a esa cadena transitiva. `proc-macro-error2` llega desde `gpui → stacksafe → stacksafe-macro` y Rust 1.100.1 lo marca por compatibilidad futura. Se conserva el lockfile fijado. Para una actualización posterior, validar primero el grafo resultante, el binario y la ventana Windows con la versión candidata de GPUI. Los logs de ambas auditorías repetidas quedaron en `target/g0-evidence/final-measure`.

Alacritty 0.26.0 conserva la revisión upstream `94e7c8874e526b1e67b349d9ba30ddf81669119e`, checksum de la crate `bda177466b9524d59f1b12f0dd30b68696788e9992a7e959021c4a0ed96fcf59` y licencia Apache-2.0. Las regresiones de ciclo de vida verifican creación fallida, salida, stop, fuerza y limpieza de descendientes. [Justificación, alcance y procedencia](../../vendor/alacritty_terminal/RYFTCODE-PATCH.md).

El primer intento de Codex heredó `TERM=dumb`. La app ahora anuncia `TERM=xterm-256color` y `COLORTERM=truecolor` en cada hijo. Un segundo intento mostró el diálogo de actualización en el panel GPUI. La sonda añade `-c check_for_update_on_startup=false` solo a su invocación y usa la versión instalada, con sandbox de solo lectura. El smoke se repitió con el proceso padre en `TERM=dumb` y aprobó. La autenticación existente se conservó, y la prueba de compatibilidad local transcurrió sin enviar mensajes al modelo. [Inicialización de Codex CLI](https://github.com/openai/codex/blob/main/codex-rs/cli/src/main.rs).

## Métricas de la validación final

Cinco corridas release al 100 % en Windows x64 y RTX 3060 Laptop. Todos los shells reales confirmaron un comando local de ida y vuelta antes de la muestra en reposo. Luego todos los procesos de cada escenario produjeron 360 líneas y se cerraron. El render muestra como máximo los dos paneles de G0. La ventana se detectó por HWND visible del PID y se sondeó cada 25 ms. La interacción se midió al aparecer el resultado del comando en el grid de Alacritty. CPU de RyftCode normalizada sobre 20 CPU lógicas durante aproximadamente cuatro segundos. GPU dedicada y compartida son muestras PDH por PID agregadas entre adaptadores.

| ConPTY | Ventana visible / callback GPUI, ms | Shell interactivo, ms | Privada / working set app, MiB | CPU app, % host | GPU dedicada / compartida, MiB |
|---:|---:|---:|---:|---:|---:|
| 0 | 667,56 / 694,26 | — | 86,91 / 55,38 | 0,3317 | 26,01 / 0,89 |
| 2 | 555,73 / 571,86 | 1584,77 | 102,29 / 61,55 | 0,1167 | 26,01 / 1,28 |
| 4 | 718,29 / 733,14 | 1691,29 | 115,11 / 68,18 | 0,1359 | 26,01 / 1,28 |
| 8 | 504,27 / 523,15 | 1718,13 | 140,05 / 77,10 | 0,1365 | 26,01 / 1,28 |
| 20 | 506,74 / 549,60 | 2511,60 | 257,65 / 109,90 | 0,9957 | 33,20 / 1,71 |
| 20, repetición | 1260,68 / 1359,69 | 5367,68 | 215,33 / 105,60 | 0,4483 | 26,08 / 1,50 |

Los PowerShell sumaron 122,43 MiB privados a 2 sesiones y 1242,36 MiB en la primera corrida de 20, contabilizados aparte del proceso RyftCode. El intento adicional con PresentMon a 2 sesiones midió 496,80 ms hasta HWND visible y 1099,54 ms hasta el resultado del comando en el grid. El objetivo exploratorio de 1 s se cumplió para HWND visible en las dos corridas finales de 2 sesiones. El resultado del comando tardó 1,10–1,58 s. La repetición de 20 mostró variación de arranque, CPU, RAM y GPU en el mismo release. La captura física de presentación quedó sin ejecutar. [Muestras JSON del release](evidence/G0-metrics.json).

PresentMon consume eventos ETW de DXGI, DxgKrnl y composición. El recolector filtra PID, fase QPC y swap chain dominante, usa los frames con presentación registrada y calcula FPS e intervalos p50/p95. El modo de teclado exige al menos 20 muestras asociadas por ETW y una ventana sin ratón. ETW estima presentación del sistema operativo. Para medir luz efectiva de pantalla haría falta instrumentación física. Los callbacks de GPUI y la disponibilidad de snapshots se registran como hitos distintos. Un hook de `Present` de DXGI mediría la entrega al subsistema gráfico. Se priorizó PresentMon porque evita modificar el renderer y conserva el CSV como evidencia. Su binario x64 portátil 2.6.1 coincide con el SHA-256 publicado `809C339627136CB618B1C702A330045614D90BED42A9A4C74F0D817D8142845A`. Windows devolvió acceso denegado al abrir ETW y no se alteraron permisos. [PresentMon Console](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md).

### Memoria privada

La ventana sin ConPTY ya utiliza 86,91 MiB privados, 6,91 MiB por encima del objetivo exploratorio. Incluye GPUI, DirectWrite, fuentes registradas, DirectX, el proceso nativo y el layout. Los datos identifican el piso combinado. El paso de 0 a 2 incorpora 15,38 MiB. Los dos paneles y el tamaño de ventana permanecen constantes entre los escenarios de 2 a 20 sesiones. A 20 sesiones se observaron 215,33–257,65 MiB privados y 26,08–33,20 MiB de GPU dedicada. Las dos corridas alcanzaron los marcadores de carga y cierre. La variación requiere un perfil por fase con más repeticiones antes de atribuirla a recursos o asignaciones concretas.

El inventario de fuentes identifica el atlas DirectX de glifos y texturas de GPUI y su caché de shaping. A nivel de sesión, el código reserva dos buffers circulares ConPTY de 1 MiB, una grilla activa y una alterna. El scrollback permite hasta 10 000 líneas por terminal y crece con la salida. La muestra de reposo precede a la carga, así que las cifras no cuantifican el historial lleno. Cada snapshot visible asigna un vector y texto por celda no vacía. El renderer solicita otro texto propio al llamar a `shape_line`. Esas asignaciones explican trabajo potencial bajo repintado. Los datos actuales no permiten atribuir MiB a una caché o llamada de asignación específica. La optimización posterior puede empezar con un perfil de heap por fase, cuantificar el coste de recapturar snapshots sin cambios y probar agrupación de shaping por tramo cuando se conserven ancho doble y combinantes. Se mantiene estable el renderer aprobado.

## Métricas de ejecuciones anteriores

Una ejecución release al 100 %, RTX 3060 Laptop con DirectX por hardware, driver 610.88 r610_85, dos PowerShell. La muestra de CPU duró 5.019 s y se normalizó sobre 20 procesadores lógicos. Las pruebas de latencia y carga usan un binario de test, sin GPUI.

| Medición | Resultado |
|---|---:|
| Primer callback GPUI / ambos fixtures listos | 478.6 / 1631.7 ms |
| Memoria privada / working set de RyftCode | 111.32 / 75.15 MiB |
| CPU de RyftCode en reposo | 0.467 % |
| Memoria privada de cada PowerShell | 61.52 / 61.71 MiB |
| Working set de cada PowerShell | 79.70 / 79.95 MiB |
| Envío a ConPTY → snapshot, mediana / p95, 40 muestras | 18.87 / 32.78 ms |
| 20 ConPTY, listas / marcadores / salida total | 1.182 / 2.018 / 2.302 s |
| FPS, p95 tecla→presentación y memoria GPU en esta ejecución anterior | NOT TESTED |

El smoke del release actualizado con las pruebas VT/IME también terminó con salida 0. A escala 100 %, el primer callback llegó en 554.4 ms y ambos fixtures en 1040.1 ms. La app midió 112.27 MiB privados, 84.32 MiB de working set y 0.1245 % de CPU en 5.022 s. Ambos shells salieron. Los datos crudos están en `target/g0-evidence/vt-ime/smoke`.

La memoria privada superó los 80 MiB exploratorios. La disponibilidad de ambos fixtures superó 1 s en esta muestra. El tiempo hasta el primer callback GPUI fue inferior a 1 s. Los logs crudos están en `target/g0-evidence/completion`. La medición de latencia a snapshot no incluye el teclado físico ni la presentación en pantalla.

## Cambios y reproducción

- `Cargo.toml`, `Cargo.lock`, los manifiestos de ambas crates y `deny.toml` fijan el grafo de Windows y la política de licencias y fuentes.
- `native/mod.rs` ajusta el layout al cliente Win32 medido, captura Ctrl+Tab y acota la espera de cierre. `native/smoke.rs` registra escala y geometría. `app-smoke.ps1` guarda el HWND para vincular la captura con el proceso medido.
- `session.rs` limpia el grupo tras salir el shell y aplica la normalización de pegado. `vendor/alacritty_terminal` mantiene el backend Alacritty con los arreglos locales de propiedad y cierre.
- `tests/interaction.rs` y `tests/lifecycle.rs` ejercitan ConPTY real. `docs/progress.md`, el roadmap, el ADR y este informe registran el gate.
- `native/measure.rs` delimita la carga con QPC y `tests/fixtures/g0-measure.py` recoge HWND, procesos, GPU por PID y métricas de presentación ETW. `native/mod.rs` y `app-smoke.ps1` permiten lanzar la CLI de Codex instalada dentro de la ventana.

Desde un Developer PowerShell MSVC x64 con Rust fijado, `rc.exe` y `fxc.exe` disponibles:

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --workspace --release --locked
.\tests\fixtures\app-smoke.ps1 -EvidenceDir target/g0-evidence/completion/reproduction
cargo test -p ryftcode-terminal --locked twenty_sessions_stay_live_and_exit -- --ignored --nocapture
cargo test -p ryftcode-terminal --locked powershell_input_to_snapshot_latency -- --ignored --nocapture
$env:RYFTCODE_G0_PWSH = (Get-Command pwsh.exe -CommandType Application).Source
cargo test -p ryftcode-terminal --locked installed_pwsh_round_trip -- --ignored
$env:RYFTCODE_G0_PYTHON = (Get-Command python.exe -CommandType Application | Select-Object -First 1).Source
cargo test -p ryftcode-terminal --test interaction --locked native_vt_client_receives_bracketed_paste_and_mouse -- --ignored --nocapture
cargo audit --target-arch x86_64 --target-os windows
cargo deny --locked check
```

Para repetir la matriz y la prueba gráfica con Python x64 y PresentMon portátil, desde la raíz del proyecto con el release de esta validación:

```powershell
$release = 'target/g0-final/release/ryftcode.exe'
$codex = (Get-Command codex.exe -CommandType Application | Select-Object -First 1).Source
$env:RYFTCODE_G0_CODEX = $codex
./tests/fixtures/app-smoke.ps1 -ExePath $release -CodexPath $codex -EvidenceDir target/g0-evidence/codex-repro
foreach ($n in 0,2,4,8,20) {
    python tests/fixtures/g0-measure.py --exe $release --sessions $n --output "target/g0-evidence/repro-$n"
}
$presentMon = '.g0-local/quality/presentmon/PresentMon-2.6.1-x64.exe'
python tests/fixtures/g0-measure.py --exe $release --presentmon $presentMon --sessions 2 --output target/g0-evidence/etw-repro
python tests/fixtures/g0-measure.py --exe $release --presentmon $presentMon --sessions 2 --keyboard --output target/g0-evidence/etw-keyboard
```

Usar carpetas de salida nuevas al repetir. Las dos últimas corridas requieren una cuenta que ya tenga permisos de recolección ETW. Para la corrida de teclado, enfocar el panel izquierdo antes de que termine el reposo de seis segundos, esperar esos seis segundos y escribir durante los siguientes 25 s. Usar texto local sin Enter, con pausas breves y sin ratón hasta terminar. Comparar `summary.json` con el CSV crudo antes de aceptar la muestra. El proceso se cierra al terminar.

En el host del spike puede usarse `.g0-local/cargo-local.ps1` en lugar de `cargo` para exponer las herramientas aisladas. El acceso a ConPTY requiere una sesión donde Windows permita adjuntar el hijo a la pseudoconsola.

La evidencia de estas pruebas está en `target/g0-evidence/vt-ime`. Formato, Clippy, 13 pruebas ordinarias y la prueba dirigida de 66 bytes terminaron con salida 0. El cliente utiliza el modo VT de la consola de Windows y lee los bytes de su entrada real. El fixture está en `tests/fixtures/native-vt-input.py`. Se generó el release actualizado en `target/g0-vt-ime/release/ryftcode.exe` porque Windows devolvió acceso denegado al sustituir el ejecutable anterior. El build alterno terminó con salida 0 y su SHA-256 es `49ADCEF2145B95FA9EFD585834EA82292CC4C13B23F9B224782D5D05192E0749`.

## Protocolo de reproducción manual

El propietario ya confirmó el escalado, el cambio de panel y el copiado y pegado. Los pasos se conservan para repetir la prueba y documentar las comprobaciones restantes.

1. En el ejecutable release, ejecutar `'panel-izquierdo'` a la izquierda. Pulsar Ctrl+Tab y ejecutar `'panel-derecho'`. Volver con Ctrl+Shift+Tab y después hacer clic en el otro panel. Comprobar el borde naranja y los marcadores independientes. Probar Tab y flechas en PowerShell.
2. Ejecutar `'COPIA-A'; 'COPIA-B'`. Seleccionar las dos líneas con el ratón, copiar con Ctrl+Shift+C y pegar en un editor local para comprobar ambas líneas. Pegar texto de dos líneas en RyftCode con Ctrl+Shift+V y probar Cancelar y Aceptar. Ejecutar `Start-Sleep -Seconds 30` y pulsar Ctrl+C. Comprobar que vuelve el prompt y que la otra sesión sigue activa.
3. **IME.** Con un IME de composición ya instalado, pulsar Win+Espacio y elegirlo. En el panel izquierdo escribir `nihongo` en modo japonés. Pulsar Espacio y capturar la preedición, el cursor y la lista de candidatos anclada al cursor. Pulsar Esc hasta cancelar toda la composición y verificar que ambos prompts estén intactos. Repetir, elegir `日本語` y confirmar una sola vez con Enter. Verificar que aparezca una copia solo en el panel activo. Repetir cerca del borde inferior. Si Win+Espacio ofrece solo inglés, registrar BLOCKED y pedir autorización para disponer de un IME de prueba.
4. **TUI VT.** Desde PowerShell dentro de RyftCode ejecutar `python -I .\tests\fixtures\native-vt-input.py --manual`. Esperar `VT-INPUT-READY`. Copiar dos líneas en otro editor, `日本語` y `第二行`, sin salto final, y pegar con Ctrl+Shift+V. Aceptar el diálogo de pegado. Hacer clic y arrastrar con el botón izquierdo sin Shift. Repetir el arrastre con Shift, copiar con Ctrl+Shift+C y verificar la selección en el editor. Finalmente escribir `VT-END!` desde el teclado. Guardar la captura de `VT-BRACKETED`, `VT-PRESS`, `VT-DRAG`, `VT-RELEASE` y el resultado de selección.
5. **DPI.** Elegir 100 %, 125 %, 150 % y 200 % en Configuración de pantalla, una escala por vez, y reabrir RyftCode en el monitor medido. Para cada escala ejecutar `app-smoke.ps1 -ExePath $release -EvidenceDir target/g0-evidence/dpi-150`, cambiando el sufijo. Guardar una captura por escala y verificar en la salida `scale`, viewport lógico y cliente físico. En una ventana normal ejecutar `[Console]::WindowWidth; [Console]::WindowHeight` antes y después de arrastrar un borde. Revisar grilla, cursor, CJK, fuentes y barra inferior. Restaurar el escalado elegido originalmente.
6. **Codex.** Ejecutar `& $release --g0-codex $codex`. En el panel izquierdo escribir `g0-é-漢字` sin Enter, mover el cursor con las flechas e insertar un carácter. Cambiar al panel derecho con Ctrl+Tab y verificar que allí siga PowerShell. Volver a Codex, reducir y agrandar la ventana y comprobar que el compositor se reubica y sigue editable. Con salida suficiente, verificar la rueda hacia arriba y abajo en el scrollback. Pulsar Ctrl+C y observar la reacción. Usar `/exit` para confirmar que Codex sale y PowerShell sigue vivo. Si se necesita validar cancelación de una respuesta activa, iniciar una consulta breve y sin datos del proyecto y pulsar Ctrl+C mientras responde. Registrar ese caso por separado de la cancelación de texto local.
7. **Cierre.** Con los dos procesos activos, cerrar la ventana una vez con **Cancel** y una vez con **Stop sessions and close**. Conservar resultados y capturas por escala.
