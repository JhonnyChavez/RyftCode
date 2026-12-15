# ADR-0001 — Stack y transporte para G0 en Windows

- **Estado** probado en release Windows x64, gate PENDING
- **Fecha** 2026-12-09
- **Tareas** G0-02 a G0-10

**Cierre administrativo posterior.** El propietario autorizó **GO CONDICIONADO para iniciar G1**. Se conserva el resultado técnico original **PENDING**. La deuda de compatibilidad e interacción bloquea la aprobación de G1. [Registro de deuda](../technical-debt.md).

## Decisión para el spike

El workspace fija Rust estable 1.100.1 para Windows MSVC x64, GPUI 0.2.2 y `alacritty_terminal` 0.26.0. `ryftcode` compone la ventana GPUI y dos sesiones. `ryftcode-terminal` encapsula Alacritty, los comandos y snapshots de pantalla. GPUI recibe snapshots no bloqueantes y dibuja en su propia superficie nativa. Los shells Windows PowerShell 5.1 se abren con `-NoProfile` por ruta absoluta del sistema.

Cada sesión usa el backend ConPTY de Alacritty y un único worker para sondeo, parseo, resize y escritura. El `EventLoop` de Alacritty 0.26.0 usa un canal sin capacidad y acumula los mensajes de entrada en una segunda cola sin límite. Para conservar límites verificables en G0, el worker usa directamente la interfaz `EventedPty` de la misma versión, con una cola de 64 comandos, un límite de 16 KiB por entrada, respuestas VT acotadas y una notificación de render pendiente por sesión. El resize pasa por el mismo worker y aplica la misma dimensión al emulador y a ConPTY. La API pública del backend registra fallos de resize internamente y no devuelve su resultado al llamador. La aceptación requiere observar el tamaño desde el proceso hijo.

## Alternativas y licencias

| Candidato | Licencia declarada | Resolución G0 |
|---|---|---|
| GPUI 0.2.2 | Apache-2.0 | Integración directa y una sola dependencia de GPUI |
| GPUI Kit | MIT o Apache-2.0 según el repositorio | Opcional. Sus revisiones de GPUI añaden otro eje de compatibilidad al spike |
| Alacritty Terminal 0.26.0 | Apache-2.0 | Emulador y backend ConPTY. MSRV declarado 1.85 para la librería |
| gpui-terminal 0.1.0 | MIT o Apache-2.0 | Evaluado como referencia. Declara OSC 52, usa Alacritty 0.25.1 y su ejemplo usa portable-pty |
| portable-pty | MIT | Alternativa para el transporte si falla Alacritty TTY. Requiere otra decisión |
| Winit con WGPU | Distintas licencias por dependencia | Requiere evidencia de bloqueo y autorización del propietario para cambiar el renderer |

Se incorporaron Azeret Mono e Inter desde el [commit upstream de Google Fonts](https://github.com/google/fonts/tree/fc680355b6e85bae8ee2f8043206b960d10d163e), con sus avisos SIL OFL 1.1. Los SHA-256 son `F13962C26C1BAA864AFF7768364001F9BCA6E506F41B9A3037C0D6A31E2CA736` y `29160A80FF49DDCAB2C97711247E08B1FAB27A484A329CE8B813D820DC559031`, respectivamente. Los fallbacks de G0 son Consolas y Segoe UI. La revisión de licencias transitivas y la licencia propia siguen abiertas.

El brief de UI distingue la espera de entrada de las aprobaciones, mientras que el manual de marca reserva un único estado ámbar de espera. Se mantiene la precedencia de `AGENTS.md`: entrada en azul `#38BDF8`, aprobación en ámbar `#F59E0B`. G0 expone estados del proceso shell.

## Riesgos y evidencia de gate

Alacritty 0.26.0 adquiría handles de ConPTY antes de proteger todas las rutas de fallo de `CreateProcessW`. El parche local conserva versión, emulador y transporte. El backend toma propiedad de handles y atributos con RAII, asigna el proceso al Job Object de cierre automático desde su creación y une los workers de los pipes después de cerrar ConPTY. Asignar el Job tras arrancar habría dejado una carrera para los procesos creados por el shell. Se usan las entradas ConPTY del sistema para mantener definida la procedencia de la biblioteca. [Parche y procedencia](../../vendor/alacritty_terminal/RYFTCODE-PATCH.md). [Windows Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects).

Ctrl+C envía ETX al shell enfocado. Stop cierra ConPTY y el Job, mientras Force quit termina el proceso principal mediante su handle y el lanzamiento atómico conserva dentro del Job los descendientes normales. Si el shell sale por su cuenta, se terminan los miembros restantes y se drena el búfer recibido. Se verificaron fallos reales de creación, Stop, Force quit, salida inesperada y cancelación por `Drop` con handles de los descendientes. Los procesos iniciados mediante servicios o brokers fuera del grupo quedan fuera de esa garantía.

Las peticiones OSC 52 se ignoran, los enlaces OSC 8 no se abren y la aplicación no persiste salida. Las respuestas de terminal permitidas se limitan al proceso de esa sesión. El release corregido mostró los dos shells por GPU al 100 %. El propietario confirmó el escalado, el cambio de panel y el copiado y pegado. Un cliente VT nativo confirmó el pegado enmarcado y el protocolo de ratón SGR por ConPTY. [Matriz vigente del gate](../reports/G0-FINAL-REPORT.md).

Las versiones y contratos se verificaron en las fuentes primarias de los candidatos. [GPUI 0.2.2](https://docs.rs/crate/gpui/0.2.2), [GPUI Kit](https://github.com/longbridge/gpui-kit), [Alacritty Terminal 0.26.0](https://docs.rs/crate/alacritty_terminal/0.26.0), [EventLoop fijado](https://docs.rs/crate/alacritty_terminal/0.26.0/source/src/event_loop.rs), [gpui-terminal 0.1.0](https://docs.rs/crate/gpui-terminal/0.1.0).

## Compatibilidad de terminal e instrumentación

El arranque de Codex CLI 0.147.0 heredó `TERM=dumb` del proceso invocador y quedó esperando sin mostrar la TUI esperada. La reproducción con `TERM=xterm-256color` llegó al encabezado por ConPTY, aceptó UTF-8 y siguió funcionando después del resize. RyftCode anuncia `TERM=xterm-256color` y `COLORTERM=truecolor` en el bloque de entorno de cada hijo. La sonda omite la comprobación de actualización solo en su invocación, conserva la autenticación existente y prueba el Codex instalado junto a PowerShell con sandbox de solo lectura. [Inicialización de Codex CLI](https://github.com/openai/codex/blob/main/codex-rs/cli/src/main.rs).

Se mantienen los callbacks de GPUI, el primer snapshot interactivo y los eventos de presentación como hitos distintos. QPC correlaciona la carga real de ConPTY con PresentMon ETW. PDH toma la memoria GPU del PID de RyftCode y Win32 toma CPU, RAM y disponibilidad del HWND. DXGI se mantiene bajo GPUI. Una llamada a `Present` describiría la entrega de la imagen al sistema gráfico. Se eligió ETW para medir presentación observada por Windows con un CSV reproducible y sin introducir un hook en producción. La cuenta de prueba recibió acceso denegado al iniciar la traza. [PresentMon Console](https://github.com/GameTechDev/PresentMon/blob/main/README-ConsoleApplication.md).

La ventana final sin sesión midió 86,91 MiB privados y con dos sesiones 102,29 MiB. El coste base incluye GPUI, DirectWrite, DirectX y el layout. El incremento incluye el emulador y los recursos de ConPTY. La composición IME en Windows, la interacción física, la evidencia DPI por escala y la medición ETW siguen pendientes. Los 11 avisos de mantenimiento y el análisis de memoria están en el [informe final](../reports/G0-FINAL-REPORT.md).
