# RyftCode

RyftCode es una terminal nativa local-first para Windows x64. Foundation usa GPUI y DirectX para la ventana, y Alacritty con ConPTY para ejecutar shells en pestañas y paneles independientes.

## Compilar y ejecutar

Desde una consola de desarrollo x64 de Visual Studio, con Rustup, MSVC y Windows SDK disponibles, ejecutar desde la raíz:

```powershell
cargo build --workspace --locked
cargo run -p ryftcode --locked
cargo test --workspace --locked
```

El proyecto fija Rust 1.100.1 para MSVC x64. El SDK debe exponer `rc.exe` para el manifiesto DPI de GPUI y `fxc.exe` para el build release, vía `PATH` o `GPUI_FXC_PATH` en el caso de `fxc`. Los assets de Azeret Mono e Inter incluyen sus avisos OFL en `assets/fonts`.

## Usar el workspace

- **New session** abre un shell o un ejecutable local .exe. El formulario permite elegir el directorio inicial.
- **Split right** y **Split down** añaden un panel. Arrastrar el separador ajusta la distribución.
- **Maximize pane** libera el área de trabajo para un panel. **Restore pane** recupera la distribución.
- **Close pane** cierra la vista. La sidebar permite volver a adjuntar la sesión. En **…** están **Rename**, **Stop**, **Force quit** y **Close session**.
- Ctrl+Shift+T abre el formulario. Ctrl+Tab cambia de pestaña con varias pestañas o de panel dentro de una sola. Ctrl+Shift+PageUp/PageDown cambia de panel y Ctrl+Alt+PageUp/PageDown reordena la pestaña activa.
- Ctrl+Shift+E alterna la sidebar, Ctrl+Shift+F busca en el scrollback activo, Ctrl+Shift+M abre las acciones de sesión y Ctrl+Shift+F12 enfoca la barra de herramientas. Ctrl+Shift+P está reservado para Command Palette.

Consulte el [informe de Foundation](docs/reports/G1-FINAL-REPORT.md) y la [deuda del gate](docs/technical-debt.md).

## Pruebas de terminal

- Hacer clic en cada panel y ejecutar `$PID`. Verificar que los PID son distintos y que comandos introducidos en un panel se ejecutan solo en ese shell.
- Redimensionar la ventana y comprobar `[Console]::WindowWidth` en ambos paneles.
- Ejecutar `& .\tests\fixtures\terminal-fixture.ps1 -StressLines 500` para comprobar truecolor, Unicode, alternate screen y scrollback con salida local determinista.
- Probar Ctrl+C con `Start-Sleep -Seconds 30`. Seleccionar texto con el ratón y usar Ctrl+Shift+C / Ctrl+Shift+V. Mantener Shift para seleccionar si una TUI está capturando el ratón.
- Usar **Stop** para cerrar la pseudoconsola y **Force quit** para terminar el proceso raíz. Cerrar la ventana pide confirmación si quedan sesiones activas.

`python tests/fixtures/conpty-host-probe.py` verifica la capacidad ConPTY del host sin depender del binario Rust. Se debe ejecutar desde una sesión Windows que permita adjuntar procesos hijos a una pseudoconsola.

```powershell
cargo build --workspace --release --locked
.\tests\fixtures\app-smoke.ps1
cargo test -p ryftcode-terminal --locked twenty_sessions_stay_live_and_exit -- --ignored --nocapture
```

El smoke abre una ventana nativa transitoria, ejecuta en ambos PowerShell la fixture local, registra el primer callback de frame y las métricas de proceso, y comprueba que ambos shells hayan salido al cerrar. Deja los datos en `target/g0-evidence`. La política de ejecución de scripts se ajusta solo para los dos procesos de prueba.

Las verificaciones, las métricas y el checklist manual están en el [informe final de G0](docs/reports/G0-FINAL-REPORT.md). [Registro de ejecución](docs/progress.md) · [ADR del spike](docs/adr/0001-g0-stack-windows.md).
