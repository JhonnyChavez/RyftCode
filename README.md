# RyftCode

**Native Agent Workspace para Windows x64.** Abre terminales reales en paralelo, organiza sesiones por proyecto y revisa cambios de Git desde el mismo escritorio.

*Parallel by nature.*

![RyftCode con un diff Git y una terminal PowerShell activa en un proyecto de prueba](docs/reports/evidence/g3-local-validation/23-mixed-workspace.jpg)

## Qué puedes hacer

- **Terminales paralelas.** Abre PowerShell u otro ejecutable local en pestañas y paneles redimensionables. Cada sesión tiene su propio proceso y pseudoconsola.
- **Workspace por proyecto.** Abre directorios locales desde el Hub, navega por archivos y recupera el layout guardado. Las terminales restauradas requieren un lanzamiento explícito.
- **Revisión de código.** Consulta archivos de solo lectura y cambios staged, unstaged y untracked. Abre un diff unificado o lado a lado y conserva una terminal debajo. El panel indica cuándo la cobertura del worktree es parcial.
- **Memory local.** Guarda notas explícitas con ámbitos personal, de proyecto o de módulo. SQLite conserva sus revisiones.

RyftCode usa Rust, GPUI y DirectX para la interfaz, Alacritty con ConPTY para la terminal, Windows Job Objects para supervisar procesos y SQLite para persistencia local. La interfaz usa Inter y el terminal y el visor usan Azeret Mono.

## Compilar desde código fuente

Usa Windows x64, Rustup y una consola de desarrollo x64 de Visual Studio con MSVC y Windows SDK. El toolchain está fijado en [rust-toolchain.toml](rust-toolchain.toml). El SDK debe exponer `rc.exe` y `fxc.exe`. Si `fxc.exe` está fuera del PATH, indica su ruta con `GPUI_FXC_PATH`.

```powershell
cargo build --workspace --release --locked --target x86_64-pc-windows-msvc
cargo test --workspace --locked
```

Cargo genera el ejecutable en `target\x86_64-pc-windows-msvc\release\ryftcode.exe`. Para validar un candidato del proyecto, usa el procedimiento de identificación y ejecución de [SEC-G1-001](docs/reports/SEC-G1-001-INCIDENT-REPORT.md).

## Estado de G3

La captura corresponde al candidato de validación local de G3. Esa revisión pasó 124 pruebas del workspace y cuatro optativas de terminal en Windows x64. La [revisión posterior de los visores y Git](docs/reports/G3-TARGETED-STABILIZATION.md) pasó 127 pruebas principales y se comprobó con tres bloques de cambios separados. G3 sigue **PENDING** y SEC-G1-001 sigue **OPEN**. OpenCode ACP dispone de pruebas de contrato y fixtures. La aceptación con el proveedor real y el contraste independiente continúan pendientes. [Resultados de validación](docs/reports/G3-LOCAL-VALIDATION.md) · [Roadmap](docs/roadmap.md).

## Documentación y licencia

- [Arquitectura](docs/architecture.md)
- [Especificación de interfaz](docs/RYFTCODE-UI-UX-MASTER-SPEC.md)
- [Integración de agentes](docs/agent-integration.md)
- [Registro de ejecución](docs/progress.md)
- [Licencia MIT](LICENSE)
