# G2 · Proveedores y perfiles

**Contrato de integración, pendiente de implementación.** El alcance de G2-04 y G2-05 incluye Codex CLI, Claude Code, OpenCode, Gemini CLI, PowerShell 7, Windows PowerShell, Command Prompt y ejecutables personalizados. WSL se reconoce cuando esté instalado, conforme al roadmap. La matriz física registrará las versiones realmente verificadas en Windows.

`AgentDiscovery` examina PATH y rutas seleccionadas. Distingue ejecutable encontrado, ausente o inválido y versión detectada o desconocida. El sondeo usa un timeout y se ejecuta fuera de GPUI. `AgentRegistry` presenta proveedores y shells con esos estados. La autenticación se resuelve con la CLI oficial. La versión y la presencia del ejecutable no demuestran el estado de la cuenta.

`AgentLauncher` entrega ejecutable, directorio y argumentos estructurados al `SessionManager` existente. Los `.cmd` requieren una ruta explícita y un dialecto de argumentos que preserve los límites de cada argumento. Si una combinación no se puede representar con seguridad, se rechaza con un error. Launchers desconocidos quedan como no compatibles. El agente usa el modelo, autenticación y permisos configurados por el usuario o proveedor. RyftCode conserva sus confirmaciones de proceso y pantalla.

`AgentProfile` contiene nombre, proveedor, ejecutable, directorio predeterminado y argumentos estructurados validados. Los parámetros que se puedan persistir deben ser no sensibles. El ambiente de perfil se limita a nombres admitidos y valores no sensibles. El usuario aporta credenciales al mecanismo oficial. Las configuraciones de proveedor no se importan ni se copian a SQLite, TOML o logs. Un argumento que incluya un secreto requiere que el proveedor lo resuelva por su canal seguro.
