# ADR 0005 · Transición condicionada a G3 y secuencia de integración

**Aceptado administrativamente para desarrollo condicionado de G3 · 12 de diciembre de 2026.**

## Contexto

El propietario autorizó iniciar G3 Agent Conversations & Review v0.3 con una primera integración vertical de OpenCode ACP. El roadmap anterior hacía depender la capa de eventos de Codex App Server y exigía autorización expresa para iniciar G3. Esa dependencia impedía desarrollar primero OpenCode. Este ADR actualiza la planificación de [ADR 0004](0004-native-agent-workspace.md) sin modificar sus decisiones de stack ni los resultados técnicos históricos.

## Decisión

Se registra un **GO CONDICIONADO administrativo para desarrollo de G3**, no un GO técnico. G0 conserva su resultado histórico y autorización condicionada; G1 y G2 siguen técnicamente **PENDING**; G2-UI-R3 está compilada y pendiente de aceptación visual; G2-CTRL-C conserva 30/30 pruebas consecutivas satisfactorias, sin afirmar resuelta la causa raíz histórica; SEC-G1-001 permanece **OPEN**. G4 y G5 no están autorizados.

Se mantienen los IDs oficiales G3-01 a G3-08. La secuencia efectiva es G3-01, G3-03, G3-04, G3-05, G3-02, G3-07, G3-06 cuando sus dependencias estén disponibles, y G3-08. Eventos y permisos son independientes del proveedor; G3-04 deja de depender de G3-02 y G3-02 sigue al primer hito vertical OpenCode. La dependencia de G2-10 se condiciona solo para el desarrollo de G3-01 y G3-07; no se elimina del gate final. Codex App Server y OpenCode ACP siguen siendo requisitos obligatorios de G3-08. Los criterios históricos permanecen en el [roadmap](../roadmap.md), que asigna subtareas formales a Mixed Workspace, File Explorer, Code Viewer, Diff Viewer, Conversation Composer y los layouts Coding y Review.

El primer hito comprende abrir un proyecto, seleccionar OpenCode, crear una conversación ACP, enviar un prompt autorizado, recibir streaming y eventos estructurados, cancelar un turno, conservar una terminal PowerShell independiente, cambiar pestañas sin destruir sesiones y cerrar de forma segura. Una fixture ACP determinista no equivale a integración real. El transporte estructurado es independiente de ConPTY y de la modalidad CLI en terminal; no se infieren estados desde texto de terminal.

**Ampliación del 14 de diciembre de 2026.** El propietario autorizó desarrollar en paralelo la parte independiente de G3-05 y G3-07. El alcance comprende el árbol mixto, explorador, visor de código, lectura Git, panel Changes, visor de diff y presets que usan los componentes disponibles. La implementación de Codex App Server sigue después del hito vertical real de OpenCode. Worktrees y atribución de cambios a agentes conservan sus dependencias originales. Para aprobar G3-08 siguen siendo obligatorias las integraciones reales de ambos proveedores y los criterios de seguridad heredados.

## Límites y consecuencias

La autorización de desarrollo no autoriza automáticamente la ejecución de nuevos binarios, consultas a modelos externos, herramientas de agentes ni operaciones destructivas. Toda validación real requiere la autorización específica aplicable; SEC-G1-001 no se extiende automáticamente a nuevos candidatos. No restaurar ejecutables en cuarentena, desactivar Defender ni agregar exclusiones. Las validaciones pendientes de G1/G2, incluida la aceptación visual y el contraste independiente, permanecen pendientes.

Se conservan Rust, GPUI, DirectX, Alacritty Terminal, ConPTY, SQLite/rusqlite, Serde, TOML, Job Objects y RAII. No se reemplaza SessionManager ni se reescribe el motor de terminal. No se inicia ningún agente al restaurar; las vistas no son propietarias de la vida de procesos o conversaciones. Se persisten metadatos mínimos, sin contenido conversacional ni credenciales por defecto. Los worktrees no son sandboxes y no autorizan operaciones Git destructivas o automáticas.

El gate técnico exige evidencia real de protocolo, seguridad, capacidades e integración autorizada de ambos proveedores, además de los criterios heredados. La transición administrativa no convierte compilaciones, mocks ni resultados históricos en evidencia de aceptación nueva.
