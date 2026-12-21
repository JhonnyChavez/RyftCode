# G3 — Integración de Intelligence r1.1

**15 de diciembre de 2026 · G3 PENDING · SEC-G1-001 OPEN.** El alcance es consolidación de G3. La implementación futura de G4–G6 sigue sujeta a sus gates y a la autorización del propietario.

## Especificación y roadmap

Se incorporó la revisión 1.1 por diferencias desde `RYFTCODE-CODEX-INTELLIGENCE-NEXT`. La especificación, la adenda de ingeniería y el ADR complementan las decisiones vigentes. Se conservaron los 74 IDs de tareas presentes en el roadmap de HEAD, incluidas las subtareas locales, R5 y los criterios de G3-08. El orden de proveedor real sigue siendo OpenCode ACP antes de Codex App Server. Las 122 pruebas principales y cuatro optativas de Foundation son resultados históricos. [Master Spec r1.1](../RYFTCODE-INTELLIGENCE-MASTER-SPEC.md) · [Roadmap](../roadmap.md) · [ADR 0008](../adr/0008-skills-interoperability.md) · [Foundation](G3-INTELLIGENCE-FOUNDATION.md).

| Fase / ID | Decisión incorporada |
|---|---|
| G3-05/07/08 | Consolidación de procedencia, pruebas dirigidas, validación física R5/Memory y preparación de OpenCode. |
| G4-I02, G4-I06 y G6-I01/I02 | File Intelligence y conocimiento derivado por proyecto, separado de preferencias aprobadas y evidencia. |
| G4-I03 | Model Gateway, capacidades y presupuestos según datos verificados. |
| G4-I04/I08 | Evaluar Agent Host separado frente a librería embebida, carga diferida y Session Event Journal con replay de estado. |
| G4-I06/I07/I11 | Decision Engine y Continuation Engine con evidencia, abstención, presupuesto y parada. La decisión de progreso carece de autoridad de permisos. |
| G4-I09/I10/I11 | Workbench contextual, gestor interoperable de Skills y RyftCode Bench sobre corpus propio. |
| G5-01/03/04/05/06 | Release Engineering, procedencia, firma, SBOM y rollback probado con SQLite. |

G4-I10 usa skills.sh como directorio externo y Agent Skills como formato. RyftCode aporta gestión nativa, importación revisada, revisión por digest, almacenamiento privado y carga contextual bajo consentimiento. La primera vía prevista es navegador externo e importación local o desde fuente autorizada. El CLI opcional y el acceso de escritorio a una API oficial requieren validación y autorización. Las observaciones sobre OIDC y compatibilidad CLI provienen del paquete. El catálogo se mantiene en el ecosistema externo. Command Code, BaseAI, Agr y Jev permanecen como referencias. No se introdujeron dependencias ni se instalaron habilidades.

## Auditoría y corrección dirigida de Memory

CAS y ámbito exacto se comprueban en SQLite. Las revisiones usan la cascada deliberada de borrado. El análisis de secretos se limita a marcadores conocidos. El preview actual presenta el texto del registro en edición. La recuperación combinada Personal/Project/Module y una vista de conflictos con resolución entre ámbitos quedan pendientes.

Cerrar Memory durante una escritura podía ocultar un fallo del repositorio. Ahora un cambio enviado y pendiente de confirmación mantiene el diálogo abierto, distingue lectura de escritura y comparte la protección de cierre de ventana de las otras operaciones de almacenamiento. Al concluir, el diálogo muestra el resultado o el error. Se añadió una prueba dirigida del estado de cierre. El esquema SQLite, el filtrado, el compositor y las sesiones conservaron su implementación. [Código](../../crates/ryftcode-app/src/native/workspace/memory.rs).

## Baseline y contraste Windows

El HEAD local es `a458f77199730c0ccc625ab34f6de7c4e3b150f2` y el índice estaba limpio al inspeccionarlo. Los informes que registran ausencia de HEAD describen sus corridas históricas. El paquete entrante y `.gitignore` ya tenían cambios. Hay archivos históricos de evidencia en Git y cinco rutas del paquete anterior en HEAD. Siguen preservados y quedaron fuera del snapshot de compilación. Las referencias privadas de OpenCode tienen cero archivos versionados según el listado actual. [Inventario Git](../../target/g3-intelligence-r2/baseline-review.json).

Se preparó localmente un snapshot de 147 entradas de compilación y del kit de validación, sin cachés, perfiles, binarios ni capturas o informes privados. El verificador existente confirmó tamaño y SHA-256 de cada entrada y ausencia de archivos no listados. El escaneo heurístico acotado de marcadores de credenciales encontró un marcador en el módulo de fixtures de almacenamiento. El resultado no certifica ausencia de secretos. Los nueve scripts del kit pasaron el análisis sintáctico de PowerShell. Los hashes históricos de R4, R5, OpenCode y Cargo.lock se cotejaron sin ejecutar los binarios. [Verificación de fuentes](../../target/g3-intelligence-r2/verified-sources.json) · [Marcador de prueba](../../target/g3-intelligence-r2/credential-marker-review.json) · [Parser del kit](../../target/g3-intelligence-r2/kit-parser.json).

SHA-256 del manifiesto local `80923639B80E2B98CA4264BEDFBBC3C01F55CE2B8EAE5AFAE076D2FD08572AB6`. Es una revisión de fuentes basada en el HEAD registrado más las correcciones locales, sin commit nuevo. [Manifiesto](../../target/g3-intelligence-r2/source-review/SOURCE-MANIFEST.csv).

El snapshot es local y queda disponible para revisión y firma. El contraste requiere un segundo entorno Windows x64 de confianza, revisión de la cadena de herramientas, builds offline independientes, inspección PE y Defender activo. El kit vigente describe los pasos y la evidencia. Se necesita autorización específica antes de trasladar fuentes, ejecutar el candidato identificado por hash, iniciar OpenCode o enviar un prompt. El R5 histórico no contiene Memory. La validación de ambos requiere un candidato integrado. [Laboratorio Windows](../windows-validation-lab.md) · [Criterios de SEC-G1-001](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).

## Matriz física pendiente

Para cada corrida registrar SHA-256, versión de Windows, modo de barra de título, resolución de cliente, DPI, fecha y evidencia. Usar una raíz de almacenamiento descartable y proyectos sintéticos.

| ID | Comprobación y evidencia esperada | Estado |
|---|---|---|
| R2-R5-01 | Nueva sesión y Hub centrados, foco/IME y búsqueda por proyecto. Capturas 01 y 02. | BLOCKED |
| R2-R5-02 | Barra unificada experimental frente a fallback. Arrastre, maximizar, Snap Layouts, resize y DPI 100/125/150/200%. Captura 03. | BLOCKED |
| R2-R5-03 | Menú por teclado, Escape y retorno de foco. Captura 04. | BLOCKED |
| R2-R5-04 | Dos ConPTY con PIDs estables al navegar, pegado y cambio de foco. Captura 05. | BLOCKED |
| R2-R5-05 | Vista Coding y restauración del layout. Captura 06. | BLOCKED |
| R2-MEM-01 | Crear en Personal, Proyecto y Módulo. Usar el mismo nombre de módulo en dos proyectos, verificar que las búsquedas no mezclen notas. | BLOCKED |
| R2-MEM-02 | IME y Unicode al editar. Previsualizar, guardar, cerrar y reabrir para verificar persistencia y revisión. | BLOCKED |
| R2-MEM-03 | Repetir clave activa en el mismo ámbito para mostrar conflicto. Comprobar que la nota inicial se conserva. | BLOCKED |
| R2-MEM-04 | Bajo un fixture con demora controlada, intentar Escape, Close y cierre de ventana durante una mutación. Registrar finalización y error provocado por separado. | BLOCKED |
| R2-MEM-05 | Desactivar, reactivar, cancelar un borrado y confirmar otro. Verificar resultados tras reabrir la base descartable. | BLOCKED |
| R2-MEM-06 | Inspeccionar el flujo local con fixture y verificar que las notas no se incorporan al prompt. | BLOCKED |
| R2-ACP-01 | En invitado autorizado, handshake, capacidades, sesión y cierre sin inferencia. Conservar identidad del ejecutable, versión efectiva y logs redactados. | BLOCKED |
| R2-ACP-02 | Corroborar la matriz de política efectiva, distinguiendo junction y enlace simbólico. Después, con autorización externa específica, streaming, Stop, segundo turno y PowerShell independiente. | BLOCKED |

[Protocolo original de R5](G3-UI-R5-NATIVE-SHELL.md#aceptación-física-pendiente) · [Matriz de OpenCode](G3-OPENCODE-LIVE-INTEGRATION.md#matriz-de-política-efectiva).

## Verificaciones de esta revisión

Windows x64. Se eligieron pruebas dirigidas sobre las áreas revisadas. Los fixtures ACP son deterministas y no inician proveedor real. El cierre físico y el contraste siguen bloqueados. [Comandos y salidas iniciales](../../target/g3-intelligence-r2/checks.txt) · [Comprobaciones finales](../../target/g3-intelligence-r2/verified-checks.txt).

| Verificación | Estado | Evidencia |
|---|---|---|
| Formato y Clippy estricto de App | PASS · 0. El primer Clippy pidió mover el auxiliar anterior al módulo de pruebas. | [Formato](../../target/g3-intelligence-r2/fmt-verified.log) · [Clippy](../../target/g3-intelligence-r2/app-clippy-verified.log) |
| Estado de cierre de Memory y geometría de R5 | PASS · dos pruebas | [Memory](../../target/g3-intelligence-r2/ui-memory.log) · [Layout](../../target/g3-intelligence-r2/layout.log) |
| Repositorio Memory y migraciones | PASS · seis pruebas, incluidas CAS, alcance, reapertura y migración desde v2 | [Memory](../../target/g3-intelligence-r2/storage-memory.log) · [Migraciones](../../target/g3-intelligence-r2/dao-migration.log) |
| Eventos, permisos y cancelación ACP | PASS · diez fixtures | [ACP](../../target/g3-intelligence-r2/acp-fixtures.log) |
| Suite completa, optativas y nuevo release | NOT TESTED en r1.1. La validación de desarrollo fue dirigida. Los resultados de Foundation conservan su fecha y revisión. | [Baseline](G3-INTELLIGENCE-FOUNDATION.md) |

La decisión técnica sigue **PENDING**. El próximo hito requiere aprobar un entorno Windows independiente y la revisión de fuentes que se trasladaría. La autorización de ejecución se vincula al hash resultante del contraste.
