# G3-01 · Contratos para agentes

**12 de diciembre de 2026 · implementación inicial, aceptación pendiente.** El GO condicionado administrativo y la secuencia de desarrollo están en el ADR 0005. [ADR](../adr/0005-g3-conditioned-transition.md).

El módulo `ryftcode_core::agent` define IDs distintos para sesión de agente, conversación, turno, herramienta, permiso y solicitud de transporte. Se distinguen conexión, sesión, turno y herramienta del estado de procesos PTY. Los adaptadores declaran explícitamente las capacidades disponibles. El registro de solicitudes limita las operaciones en curso, correlaciona respuestas y expira o retira solicitudes con reloj monotónico. El consumidor de eventos usa una cola acotada. El adaptador OpenCode es su primer consumidor.

El árbol compartido admite referencias de terminal, conversación y documento. La revisión 2 del formato de layout guarda referencias mínimas de conversación y sigue leyendo layouts de terminal de revisión 1. La restauración muestra una vista desconectada y evita iniciar un agente. Los documentos aún requieren su formato persistente y su visor. El proceso permanece asociado a la conversación cuando se cierra su vista.

Se añadieron fixtures de correlación, duplicados, expiración, cancelación, capacidades y compatibilidad de layouts. Pasaron en la suite local autorizada del 13 de diciembre. [Resultados](../../target/g3-opencode-local/evidence/fixtures.log).
