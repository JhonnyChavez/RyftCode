# ADR-0002 — Dominio y ciclo de vida de Foundation

- **Estado** adoptado para G1, sujeto a la validación del gate.
- **Fecha** 2026-12-10.
- **Tareas** G1-01 a G1-06.

La crate ryftcode-core contiene identificadores tipados, estados de proceso y tarea, eventos de terminal y un árbol de distribución acotado en memoria. El binario compone un SessionManager y la interfaz GPUI en módulos separados. El motor Alacritty sigue alojando ConPTY y sus workers. La API Win32 de geometría queda en el borde nativo. Solo se agrega una crate interna al lockfile. Se conservan las versiones de G0.

El árbol contiene identidades visuales, mientras el registro de sesiones conserva los procesos. Una sesión tiene una sola vista de escritura. Mover una vista a una pestaña conserva SessionId, TerminalId y el proceso. Cerrar una vista conserva la sesión en la barra lateral. El cierre explícito de sesión solicita confirmación y retira la entrada al terminar. El cierre global incluye procesos ocultos. Los estados de tarea del agente siguen siendo desconocidos en el modo PTY.

El roadmap reserva SQLite, proyectos, detección de CLI y recuperación tras reinicio para G2. La autorización de G1 incluye un formulario local de sesión con directorio y ejecutable explícitos. La restauración de distribución de G1 vuelve a mostrar el árbol en memoria después de maximizar. La aplicación inicia un PowerShell en la vista normal. Los modos diagnósticos de G0 conservan el número de procesos y los fixtures de referencia.

La búsqueda de texto y el render trabajan con el grid de Alacritty. El worker controla el directorio y el ejecutable para evitar I/O de rutas en el hilo gráfico. El renderer reutiliza el snapshot visible por revisión. No se deduce actividad de agente a partir del texto de terminal.

El estado técnico original de G0 queda PENDING. El propietario autorizó el inicio de G1 mediante GO CONDICIONADO y transfirió las pruebas pendientes al registro de deuda. [Informe G0](../reports/G0-FINAL-REPORT.md) · [Deuda G1](../technical-debt.md).
