# ADR 0004 · Native Agent Workspace

**Aceptado para desarrollo de G2 · 11 de diciembre de 2026.**

El propietario amplió la visión de RyftCode a un workspace nativo con proyectos, terminales y, en una fase posterior, conversaciones estructuradas y revisión de código. Las referencias de OpenCode orientan la navegación y la distribución. La marca, los SVG y los componentes pertenecen a RyftCode.

G2 añade Home, navegación GPUI y registro local de proyectos. El usuario inicia cada shell o CLI con el motor de G1, ConPTY, DirectX y Job Objects. Home oculta la vista activa y conserva las sesiones y sus pestañas. Los modos históricos de prueba conservan su arranque directo con terminales.

G2 usa PTY real y sólo informa estados de proceso observables. G3 podrá negociar capacidades, procesar eventos y solicitar aprobaciones mediante ACP o Codex App Server. El transporte estructurado tendrá su propio ciclo de vida. Las conversaciones, el compositor, Git y los paneles mixtos se reservan para G3. [Investigación](../agent-integration.md).

Se mantiene el DTO de layout v1 y el esquema SQLite de G2-01. Las sesiones y proyectos usan UUID en SQLite. GPUI y core reconstruyen los ID de ejecución al cargar un layout. Una sesión restaurada representa metadatos y carece de proceso y salida. La revisión esperada de SQLite protege las operaciones de escritura. [Diseño](../workspace-design.md).

El ADR 0003 condicionaba el inicio de G2-02 y G2-03 a la aceptación de G2-01. El nuevo encargo permite implementar G2 de forma estática mientras el entorno de validación esté bloqueado. Aceptar G2-01 sigue siendo requisito para aprobar el workspace. G0 conserva el GO administrativo condicionado, G1 queda técnicamente PENDING y las 28 pruebas históricas de G2-01 conservan sus resultados. La autorización local de ejecución sigue limitada a aquella corrida. SEC-G1-001 permanece OPEN y G3 requiere autorización de transición. [ADR histórico](0003-g2-conditioned-start.md) · [Incidente](../reports/SEC-G1-001-INCIDENT-REPORT.md).
