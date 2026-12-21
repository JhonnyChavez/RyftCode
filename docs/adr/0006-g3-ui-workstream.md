# ADR 0006 · Shell nativo y revisión en paralelo

**14 de diciembre de 2026 · Aceptado para desarrollo condicionado de G3.**

El Workspace Hub administra proyectos y vistas abiertas. Nueva sesión conserva el wordmark R3 y ofrece preparación de terminal o conversación. Ambas superficies comparten el estado del workspace, el registro local y los comandos existentes. Abrir el Hub, cambiar de proyecto, preparar un prompt o restaurar una vista no inicia procesos ni envía texto.

Hub, shell y revisión local pueden desarrollarse junto a G3-05 y G3-07, según la autorización del propietario. Los IDs auxiliares G3-UI-01 a G3-UI-12 describen aceptación de interfaz. Se conservan G3-05a a G3-05e, G3-07a y G3-07b y todos los IDs oficiales. G3-05b sigue siendo File Explorer, G3-05c Code Viewer y G3-07a Diff Viewer. Las referencias cruzadas del paquete amplían el contexto sin reasignar estos IDs.

La decoración nativa de Windows sigue siendo el camino de esta iteración. El menú y las pestañas viven dentro de la ventana hasta verificar hit-testing, Snap Layouts, DPI y accesibilidad de una barra integrada. Las capturas de OpenCode aportan agrupación y jerarquía de controles. Los gráficos, tokens y composición de RyftCode se conservan y los archivos de referencia quedan fuera de Git por contener datos de proyectos.

G3-UI-R4 usa una franja GPUI de 40 px bajo la decoración nativa. Las pestañas internas de revisión cambian la vista activa dentro del mismo documento del layout. Se persiste la referencia seleccionada con el esquema existente. La pestaña de retorno al último archivo y la lista Git asociada viven en memoria. Las cargas siguen limitadas por el worker de revisión. La terminal inferior reutiliza el split nativo y exige un lanzamiento explícito. [Auditoría visual y límites](../reports/G3-UI-R4-VISUAL-FIDELITY.md).

G3-UI-R5 añade una variante experimental de franja única con hit-testing no cliente de GPUI/Win32 y el mismo flujo de cierre. Su activación es por proceso. La decoración Win32 permanece predeterminada hasta verificar interacción, accesibilidad y Snap Layouts. La visibilidad por contexto vive en memoria para Hub, Nueva sesión, Conversation/Coding y Review. Terminal y Parallel conservan la preferencia persistida existente. [Evidencia y criterios físicos](../reports/G3-UI-R5-NATIVE-SHELL.md).

ADR 0005 gobierna las integraciones reales. SEC-G1-001 sigue OPEN. El desarrollo y la compilación local no cambian las condiciones de autorización para abrir un candidato, autenticar, ejecutar proveedores o hacer consultas externas. OpenCode real precede a Codex App Server. G4 y G5 quedan fuera de alcance. [ADR 0005](0005-g3-conditioned-transition.md) · [Especificación](../RYFTCODE-UI-UX-MASTER-SPEC.md) · [Roadmap](../roadmap.md).

## Seguimiento Product Experience

El propietario revisó las 22 capturas de R6 y pidió que la validación técnica se separara de la aprobación visual. En el shell oscuro, los tokens actualizados son canvas #0B0B0B, superficie #171717, elevada #202020, hover #292929, selección #343434 y borde #2B2B2B. Inter, el wordmark geométrico y el acento #FF5722 se conservan. JetBrains Mono es referencia visual y sigue disponible donde la configuración y la instalación la admiten. Las preferencias y defaults de terminal se preservan. Su fondo ANSI base se mantiene separado del canvas.

La navegación prioriza una acción Settings persistente, una página local de Memory y Review con un menú flotante. Las operaciones se apoyan en los servicios existentes de TOML, SQLite, Git de lectura y supervisión. Los IDs, gates y alcance de proveedores, MCP y Skills continúan según sus ADR. [Evidencia](../reports/G3-UX-R6-PRODUCT-EXPERIENCE.md).
