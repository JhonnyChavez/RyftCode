# RYFTCODE — Intelligence Foundation · G3 (siguiente instrucción a Codex)

Actúa como Principal Rust Engineer, Agent Runtime Architect, Security Engineer y GPUI Engineer. El propietario aprueba la dirección de producto: **desarrollar tecnología propia de agentes, herramientas, harness y memoria. No integrar Command Code.** Continúa sobre el repositorio actual, no empieces otro proyecto.

## 1. Importación y baseline

Lee íntegramente este paquete: `docs/RYFTCODE-INTELLIGENCE-MASTER-SPEC.md`, `docs/ROADMAP-INTELLIGENCE-CONSOLIDADO.md` y `docs/adr/PROPOSED-independent-intelligence.md`. Lee AGENTS.md, roadmap/progress/debt locales, arquitectura, Master Spec UI/UX, ADR 0004/0005/0006 y los más recientes, informes R4/R5 si existe, G3 ACP/live y SEC-G1-001. El paquete se integra por diff, no se copia ciegamente sobre documentación vigente. Asigna número libre al ADR. Conserva los IDs existentes, G3-05b/05c/07a y los resultados históricos. Enlaza spec desde AGENTS y roadmap. No inventes historial Git ni commits previos. Identifica crates reales, contratos, dependencias y cambios del usuario. Conserva referencias privadas fuera de Git y no hagas push.

## 2. Alcance autorizado de esta iteración

- Mantén prioridad del R5 y de G3 vigente. No hagas otro rediseño general. Si R5 sigue incompleto, registra su estado y continúa su implementación autorizada.
- G3-I01: integra documentación y contratos mínimos de RunScope, identidad de herramientas, efectos, capacidades, errores, evidencia, presupuesto y política. Reutiliza contratos existentes, no introduzcas runtime duplicado ni crates vacíos. No necesitas ejecutar herramientas desde estos contratos.
- G3-I02: si es independiente y no retrasa el gate, implementa Memory explícita local: scope personal/proyecto/módulo, CRUD, revisiones/CAS, conflictos, búsqueda, origen, migración aditiva, tests sintéticos y control de borrado. Sin leer conversaciones por defecto, sin extraer preferencias automáticamente, sin inferencia, sin enviar memorias a proveedores.
- G3-I03: contratos mínimos de Plan, Context manifest y Evals. Sólo datos y verificadores deterministas de fixtures; no scheduler activo, no ejecución de agentes.
- G3-I04: UI nativa de Memory si I02 está disponible y el trabajo no retrasa R5. Usa Settings existente y tokens comunes. Acciones reales, persistencia y estados de error. No agregues barra lateral permanente a New Session. Si falta una capacidad, explica o esconde, no simules.

No hacer integración efectiva de Codex App Server antes del hito real OpenCode según ADR 0005. No iniciar G4, runtime autónomo, Gateway externo, tools mutantes, MCP ni aprendizaje adaptativo. No instalar Command Code ni usar su API, código, modelos, prompts, activos o secretos. No copiar implementaciones propietarias. No añadir dependencias innecesarias. Usa Rust/GPUI/DirectX/ConPTY/Alacritty/SQLite, reutiliza storage y SessionManager.

## 3. Seguridad y QA

Las memorias son datos, no permisos. Ningún campo puede elevar un grant. Deny-by-default, scope y presupuesto verificables; contratos de grant ligados a operación, revisión y expiración. No simular sandbox ni control interno de agentes externos. Datos sintéticos únicamente; pruebas de aislamiento cross-project, Unicode, duplicados, conflictos, CAS, migración, secretos de prueba, delete e índice. No persistir prompts, tokens, credenciales ni conversaciones por defecto. No ejecutar hooks/scripts de terceros. No introducir dependencia de Command Code.

Mantén SEC-G1-001 OPEN y G1/G2/G3 gates PENDING según evidencia. Contraste Windows independiente, autorización de cada hash y permisos reales siguen exigidos. No desactivar Defender ni excluir/restaurar archivos en cuarentena. Las autorizaciones existentes no se extienden a otros candidatos. No lanzar binarios, consultar proveedores, transferir fuentes o instalar sin autorización aplicable. Pruebas permitidas: fmt/check/Clippy/tests locales conforme procedimiento, guardar salidas y códigos. Distingue compilación, pruebas ejecutadas, fixtures y aceptación real. No atribuir 107+4 pruebas históricas a código posterior. No construir release nuevo innecesariamente.

## 4. Tres subagentes como máximo

1. Arquitecto de contratos: inventario, ADR, roadmap, API types, Context/Plan/Evals.
2. Rust Storage & Memory: migraciones, scopes, CRUD/CAS, búsqueda, tests y compatibilidad.
3. GPUI/Security QA: integrar UI Memory sólo sobre servicio real, revisar foco y regresiones, políticas y threat model.

Agente principal define contratos antes de paralelizar, asigna archivos sin colisiones, revisa diff e integra. Si sólo cabe I01 por el estado actual de R5 o seguridad, completar I01 y documentar I02–I04 como pendientes, no falsear avances.

## 5. Entregables y criterio de parada

Actualizar `docs/roadmap.md`, `docs/progress.md`, `docs/technical-debt.md`, `docs/architecture.md`, `AGENTS.md` (enlaces), ADR y spec. Crear `docs/reports/G3-INTELLIGENCE-FOUNDATION.md`: baseline, inventario, archivos, decisiones, nuevos contratos, migraciones, test cases, resultados, impacto, dependencias, procedencia y bloqueos. Adjuntar salidas reales permitidas. Si hay evidencia gráfica autorizada de R5/Memory, identificar hash y captura; no usar mockups como aceptación. Informar por ID PASS/FAIL/BLOCKED/NOT TESTED, implementación vs validación. No declarar RyftCode Agent disponible. No iniciar G4.

Comienza directamente con la reconciliación y G3-I01, después ejecuta las tareas independientes permitidas. No detenerse en otro plan si se puede implementar sin comprometer G3. Al terminar, entrega resultados y próxima decisión que necesita el propietario.

RyftCode — Native Agent Workspace. Parallel by nature.
