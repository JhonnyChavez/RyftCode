# Integración de agentes y shells

Estado al 11 de diciembre de 2026. Este documento define los contratos para G2-04 y G2-05 y conserva la investigación de interfaces estructuradas para G3. No habilita ni implementa conversaciones estructuradas.

## Alcance de G2

G2 lanza herramientas ya instaladas mediante la terminal nativa existente. Cada sesión conserva una PTY real, ConPTY, Job Object y `SessionManager`; los bytes de entrada y salida siguen el mismo camino que una sesión de PowerShell. El proveedor decide autenticación, modelo, permisos y formato de su TUI.

Los lanzadores previstos son Codex CLI, Claude Code, OpenCode, Gemini CLI, PowerShell 7, Windows PowerShell, Command Prompt y un perfil de CLI personalizado. La detección de una ruta o de una versión nunca prueba una cuenta autenticada, un modelo disponible ni una capacidad de agente.

| Estado de descubrimiento | Significado | Acción disponible |
|---|---|---|
| `Installed` | Existe un ejecutable apto en PATH o en un override validado | Permitir crear la sesión PTY |
| `Missing` | No se encontró una ruta aplicable | Mostrar el requisito, sin instalación automática |
| `Invalid` | La ruta existe, aunque no es un ejecutable admisible | Rechazar el lanzamiento con diagnóstico seguro |
| `VersionKnown` | El sondeo de versión terminó dentro del límite | Presentar la versión como observación |
| `VersionUnknown` | El sondeo falló, expiró o no se aplica | Mantener el ejecutable distinguido de su versión |
| `LaunchFailed` | ConPTY o el proceso hijo no pudo iniciarse | Conservar el error de proceso, sin inventar estado de tarea |

La detección busca ejecutables nativos en ubicaciones conocidas y restringe el fallback de PATH al sistema y Program Files. Lee una cabecera PE acotada. Esta comprobación no verifica firmas ni garantiza la ejecución. **Check version** solicita confirmación antes de un único sondeo por ConPTY con Job Object, cuadrícula acotada, cuatro segundos de ejecución y hasta dos segundos para observar el cierre. Si el cierre queda sin confirmar, los sondeos se deshabilitan hasta reiniciar. La salida del ejecutable no permite inferir autenticación.

## Contrato de lanzamiento PTY

La aplicación usa el contrato `Launch` de SessionManager con una ruta de ejecutable, argumentos separados y el directorio del proyecto seleccionado. El diálogo de apertura del agente muestra la ruta elegida y el directorio para confirmación. La aplicación no interpola esos campos en una línea de shell.

Los launchers .cmd de proveedores detectados requieren una ruta local absoluta con letra de unidad y caracteres ASCII, sin espacios ni metacaracteres. La invocación usa el cmd.exe del sistema con /D y argumentos fijos de la aplicación. El directorio del proyecto se transmite por separado a ConPTY y admite espacios y Unicode. **Custom CLI** admite un .exe explícito.

Los perfiles actuales guardan etiqueta y proveedor. El lanzamiento resuelve el ejecutable conocido de ese proveedor y usa el proyecto activo como directorio si procede. SQLite conserva referencias de perfil por sesión. Las rutas del ejecutable, argumentos, variables de entorno, tokens, salida de terminal, prompts y scrollback quedan fuera del perfil persistido.

El cierre de una vista, ocultar el dock y cambiar de layout no terminan la sesión. `Interrupt`, `Stop` y `ForceKill` son operaciones distintas. Los estados de proceso provienen de los handles reales. Una TUI por PTY sólo puede informar el estado de tarea como `Unknown` salvo que una integración estructurada posterior produzca eventos autenticables.

## Confianza y límites

| Dato o acción | Fuente autorizada | Regla |
|---|---|---|
| Ejecutable y versión | PATH u override elegido, sondeo acotado | No implica autenticación ni capacidades |
| Estado del proceso | Handle y código de salida del hijo | No se infiere desde texto VT |
| Estado de tarea, aprobación y consumo | Evento de protocolo estructurado con versión negociada | Permanece `Unknown` en PTY |
| Autenticación | Flujo oficial del proveedor | RyftCode no lee ni copia credenciales |
| Entrada de terminal | Usuario mediante panel enfocado | Conserva modos VT, foco y orden de bytes |
| Datos persistidos | Repositorios G2-01 | Sin PID, secretos, prompts, transcript ni scrollback por defecto |

Todo texto de proveedores, títulos, secuencias VT, Markdown y mensajes de herramientas se trata como datos no confiables. No ejecuta comandos, no abre enlaces ni copia al portapapeles implícitamente. Las aprobaciones y el acceso adicional quedan reservados para G3, con decisión explícita del usuario y correlación por solicitud.

## Contratos reservados para G3

G3 añadirá un runtime estructurado separado de la PTY. Una conversación estructurada nunca comparte una ejecución con una TUI por defecto. El usuario elegirá un modo y la UI no presentará ambos como la misma sesión sin garantía del proveedor.

La superficie común prevista es `discover`, `capabilities`, `start`, `send_prompt`, `cancel`, `respond_approval`, `resume` y `shutdown`. Cada operación debe declarar `Unsupported`, `Unavailable` o `PermissionDenied` cuando corresponda. Los límites de framing, tamaño de mensaje, colas, concurrencia y tiempos de espera formarán parte del adaptador, sin bloquear GPUI.

### Codex App Server

La referencia oficial describe un servidor de aplicación para autenticación, historial, aprobaciones y eventos de agente en streaming. G3 podrá iniciar un hijo dedicado y comunicarse por JSON-RPC sobre stdio, con IDs correlacionados, lectura limitada de stdout JSON y stderr separado. La versión y el esquema instalados deben comprobarse antes de generar tipos o activar una capacidad. RyftCode conservará Codex CLI en la terminal real como alternativa independiente.

Fuente oficial. https://developers.openai.com/codex/app-server/

### Agent Client Protocol

ACP define un cliente que conversa con un agente mediante negociación de versión y capacidades. OpenCode documenta `opencode acp` como agente ACP y muestra `opencode` con el argumento `acp`. G3 evaluará un cliente Rust compatible con la versión negociada, sesiones, cancelación, permisos y handlers mínimos. Los handlers de archivos y terminal sólo se habilitarán tras validar su alcance y rutas. ACP no concede sandbox ni acceso global al equipo.

Fuentes oficiales. https://agentclientprotocol.com/protocol/v1/overview y https://opencode.ai/docs/cli/acp/

### OpenCode

OpenCode publica una superficie de servidor y API que describe sesiones, eventos, permisos y PTY. Su documentación de Build confirma opciones de cliente, servidor y embedding. G3 decidirá por versión si ACP o una interfaz oficial equivalente satisface el contrato. G2 se limita al launcher PTY de OpenCode ya instalado cuando el propietario el seleccione.

Fuentes oficiales. https://opencode.ai/docs/build/ y https://opencode.ai/docs/build/api

## Evidencia requerida para activar capacidades estructuradas

1. Versión y protocolo detectados sin inspeccionar credenciales.
2. Fixture de transporte que compruebe framing, orden, límite, error y cancelación.
3. Mapeo revisado de cada evento a IDs de sesión, ejecución y solicitud.
4. Prueba de que timeout, desconexión o evento malformado nunca autorizan una acción.
5. Validación nativa opt-in con un proveedor autorizado y evidencia sin secretos.

Hasta completar esa evidencia, la pantalla inicial de G2 mostrará acciones de abrir proyecto y crear terminal. No mostrará un compositor de conversación, selector de modelo o aprobación simulados.

## Referencias de diseño relacionadas

- [G2 providers and profiles](g2-providers-and-profiles.md)
- [Arquitectura](architecture.md)
- [G2-01 storage](g2-storage.md)
- [Roadmap](roadmap.md)
- [ADR de inicio condicionado](adr/0003-g2-conditioned-start.md)


## Propuesta de contrato interno G3

Los datos de `session/new` aportan el modelo y modo actuales únicamente cuando sus IDs se resuelven a nombres del catálogo del agente. La UI presenta ubicaciones declaradas y habilita rechazo de una vez si el proveedor lo ofrece, o cancelación ACP. La política efectiva y el alcance deben quedar verificados antes de habilitar Allow once. En OpenCode 1.3.13 las reglas por agente se agregan después de las generales y la última coincidencia determina la acción. [Informe de OpenCode](reports/G3-OPENCODE-LIVE-INTEGRATION.md#permisos-p0).

La implementación inicial de `ryftcode_core::agent` y el adaptador OpenCode ACP se registran en G3-01 y G3-03. La vista experimental envía texto mediante solicitud explícita y presenta fragmentos del protocolo. Los archivos, herramientas y aprobaciones gráficas quedan sujetos a la verificación de alcance y permisos. [Contratos](reports/G3-01-AGENT-ADAPTER.md) · [Integración y validación](reports/G3-03-OPENCODE-ACP.md).

Estos nombres describen límites de RyftCode, no campos ni garantías de un protocolo externo. El adaptador expondría capacidades negociadas, sesión, solicitudes correlacionadas, eventos y transporte; las operaciones no soportadas devuelven un error explícito. Mantener estados independientes de proceso, conexión, conversación, turno, herramienta y permiso. Un estado desconocido no se deduce de texto de una TUI.

La secuencia interna propuesta contempla creación de sesión, inicio/delta/fin de mensaje, inicio/actualización/fin de herramienta, solicitud de permiso, fin/cancelación de turno y error, sólo cuando exista evidencia estructurada equivalente. La implementación debe preservar orden por sesión, IDs originales necesarios para responder y resolución única de permisos; timeout, desconexión, evento inválido u opción desconocida nunca conceden permiso. Colas y mensajes acotados, backpressure, cancelación, timeouts y cierre supervisado son requisitos; invalidaciones visuales pueden coalescerse, decisiones y eventos de ciclo de vida no se descartan silenciosamente.

La secuencia aprobada coloca OpenCode ACP primero y Codex App Server después del hito vertical. El desarrollo de G3 está autorizado según el ADR 0005. La ejecución real y las consultas externas requieren sus autorizaciones específicas. Carga de conversaciones, modelos y modos se habilitan según las capacidades verificadas. La modalidad de terminal sigue usando ConPTY. [ADR](adr/0005-g3-conditioned-transition.md).

### Proveedores de modelos para OpenCode Conversation

RyftCode envía las conversaciones a la API local de `opencode acp` mediante JSON-RPC sobre stdio. OpenCode selecciona el modelo de su catálogo y se comunica con el proveedor usando su propia configuración y autenticación. La versión 1.3.13 incluye conectores para OpenAI, Anthropic (Claude), Google Gemini y endpoints compatibles con OpenAI. El catálogo habilitado depende de la versión y la configuración de OpenCode. [ACP de OpenCode](https://opencode.ai/docs/cli/acp/) · [Conectores en OpenCode 1.3.13](https://raw.githubusercontent.com/anomalyco/opencode/v1.3.13/packages/opencode/src/provider/provider.ts).

En el adaptador actual, RyftCode muestra el modelo anunciado para la sesión cuando puede resolver su nombre. La selección inicial la hace OpenCode a partir de su configuración. Las credenciales se gestionan con OpenCode. El proceso ACP de RyftCode recibe una lista acotada de variables de sistema, que excluye las claves de proveedores del entorno padre. La validación de cuentas, el cambio de modelo desde RyftCode y las consultas reales permanecen pendientes. [Selección de modelo en OpenCode 1.3.13](https://raw.githubusercontent.com/anomalyco/opencode/v1.3.13/packages/opencode/src/acp/agent.ts) · [Validación G3](reports/G3-OPENCODE-LIVE-INTEGRATION.md).

Google Gemini se puede conectar mediante el proveedor de Google en OpenCode. Google Antigravity es un agente con un servidor ACP propio, `agy acp`. Su integración directa requeriría validar ese agente, su autenticación y sus límites de herramientas en RyftCode. [ACP de Google Antigravity](https://antigravity.google/docs/ide/extensions/acp/).
