# G3 · Integración UI/UX y revisión local

**14 de diciembre de 2026 · PENDING.** A, B y C avanzan dentro del desarrollo condicionado. La aceptación visual, el contraste independiente y la integración real de OpenCode siguen sujetos a SEC-G1-001. G3-02, G4 y G5 conservan sus dependencias y alcance. [ADR 0006](../adr/0006-g3-ui-workstream.md) · [Incidente](SEC-G1-001-INCIDENT-REPORT.md).

## A · Consolidación

La especificación maestra se incorporó como referencia permanente y se enlazó desde AGENTS y el brief. Se verificaron los hashes de las 20 capturas copiadas desde el paquete. El paquete y las referencias con datos privados quedan fuera de Git. La integración del roadmap conservó los 54 IDs existentes, agregó 12 IDs auxiliares y mantuvo los resultados locales más recientes. Los IDs G3-05b, G3-05c y G3-07a conservan sus nombres y dependencias previos. [Especificación](../RYFTCODE-UI-UX-MASTER-SPEC.md) · [Roadmap](../roadmap.md).

El repositorio continúa en `main` sin primer commit. Para un primer snapshot revisado, incluir código, manifiestos, toolchain, activos propios, documentación y fixtures sintéticos. Conservar fuera del índice los candidatos, cachés, herramientas locales, archivos de autenticación, datos personales y capturas privadas. No hubo commit ni publicación.

[Proveniencia y comprobación de exclusiones](../../target/g3-ui-integration/import-validation.txt) · [Manifiesto local de referencias](../../target/g3-ui-integration/reference-manifest.csv).

## B/C · Inventario e integración

| Componente | Acción | Entrega |
|---|---|---|
| Sesiones, proyectos, SQLite y layout 3 | Reutilizar | El Hub usa los registros existentes y puede enfocar sesiones y conversaciones abiertas o restauradas sin relanzarlas. |
| Home R3 y modelos de entrada | Ampliar | Nueva sesión conserva el SVG de RyftCode. Terminal conserva lanzamiento y perfil. Conversation prepara un borrador multilínea en memoria por proyecto. Abrir la conexión conserva la confirmación existente y el borrador sólo se precarga en su editor. Enviar sigue siendo otra acción. |
| Shell y navegación | Nuevo sobre comandos existentes | Botón Menu, grupos File/Edit/View/Go/Window/Help, navegación de teclado, retorno de foco, navegación de proyectos y Settings Center sobre preferencias existentes. Windows conserva su decoración. |
| Files, Code, Changes y Diff | Ampliar | Se reutilizan los workers, límites, layouts y parsers. Se añadieron estados de filtro, apertura explícita de diff, recarga con contexto completo real y apertura del directorio local en Explorer. |
| Catálogo, autenticación, Context Inspector y ejecución del candidato | Bloqueado o pendiente | OpenCode declara el catálogo en línea. La UI muestra N/A antes de negociar. Auth y métricas reales requieren el hito D. La aceptación nativa completa requiere el hash habilitado. |

| ID | Estado de implementación | Evidencia pendiente |
|---|---|---|
| G3-UI-01 | Hub separado, búsqueda, selección y recientes con metadatos | Captura, foco, sesión viva y restauración física |
| G3-UI-02 | Menú y Hub en la barra interior con tabs existentes | Validar overflow, resize, Snap y DPI. Fallback Win32 activo |
| G3-UI-03 | Seis grupos con acciones disponibles, menú por teclado y foco de retorno | Prueba física de eventos y menú junto a ConPTY |
| G3-UI-04 | Composer dual y borrador local sin envío automático | Handshake, confirmación y envío autorizado |
| G3-UI-05 | Reutiliza detección de CLI y OpenCode ACP | Detección física y autenticación efectiva |
| G3-UI-06 | Modelo y modo N/A antes del handshake | Catálogo y cambio confirmado por el proveedor |
| G3-UI-07 | Pendiente | Gestor de visibilidad de catálogo |
| G3-UI-08 | BLOCKED | Auth oficial en laboratorio autorizado |
| G3-UI-09 | Settings Center con preservación de las preferencias existentes | Foco, estados, guardar y restaurar en ventana |
| G3-UI-10 | Mixed Workspace y presets existentes, diff con contexto completo acotado | Tabs internas y validación visual con conversación, revisión y terminal juntas |
| G3-UI-11 | BLOCKED para datos del proveedor | Inspector y datos de contexto negociados |
| G3-UI-12 | Copy path y Open containing folder para una ruta local validada | Lanzamiento físico de Explorer y rutas adicionales. Integraciones con editores pendientes |

**Alcance de la revisión.** Git conserva la cobertura parcial de worktree con conversiones. El diff de tres vías, selección por carácter y validación física UNC y reparse points siguen pendientes. La apertura en Explorer usa un argumento para un directorio local, sin ejecutar el archivo seleccionado ni utilizar asociaciones de documentos. La validación de ruta y handle no impide que otro proceso renombre el directorio antes de que Explorer lo consuma. [Contratos](../g3-review-contracts.md) · [Evidencia de la revisión anterior](G3-NATIVE-CODE-REVIEW.md).

## Pruebas locales de esta revisión

| Comprobación | Estado | Evidencia |
|---|---|---|
| Formato, check de todos los targets y Clippy estricto | PASS | Salida 0. [Formato](../../target/g3-ui-integration/fmt.txt) · [Check](../../target/g3-ui-integration/check.txt) · [Clippy](../../target/g3-ui-integration/clippy.txt) |
| Suite del workspace | PASS | 106 aprobadas, cero fallos. Incluye borrador Unicode y multilínea, navegación de menú, paths locales de Explorer, plegado y contexto completo. [Suite](../../target/g3-ui-integration/tests.txt) |
| Cuatro optativas en Windows | PASS | VT, recuperación tras ETX, PowerShell 7 y 20 sesiones ConPTY. [VT](../../target/g3-ui-integration/vt-native.txt) · [PowerShell 7](../../target/g3-ui-integration/pwsh7.txt) · [20 ConPTY](../../target/g3-ui-integration/conpty20.txt) |
| Audit y deny offline | PASS | Salida 0 y 11 avisos de mantenimiento históricos. [Audit](../../target/g3-ui-integration/audit.txt) · [Deny](../../target/g3-ui-integration/deny.txt) |
| Contexto staged e índice Git | PASS | En un repositorio sintético, el comando Git de contexto amplio devolvió las líneas 1 y 40. El índice conservó su SHA-256. Es una comprobación del contrato CLI. [Prueba](../../target/g3-ui-integration/context-index-probe.txt) |
| Foco del menú, compositor e IME en ventana; Explorer; capturas | BLOCKED | Esta corrida ejecutó fixtures y pruebas de código. Falta habilitar el candidato para la aceptación gráfica. |

La primera integración del borrador falló por visibilidad de campos y un match incompleto. La compilación final pasó tras mantener la selección del editor en Workspace y completar el contrato de formulario. [Diagnóstico inicial](../../target/g3-ui-integration/clippy-initial.txt). El aviso Rust preexistente de compatibilidad futura de `proc-macro-error2` se mantiene.

## Candidato local y siguiente verificación

El build Windows x64 con Rust y Cargo 1.100.1, lockfile fijado y caché de dependencias offline devolvió 0 en 373,27 s. Se verificaron las 129 entradas de fuentes. `Cargo.lock` conservó su hash y los cambios no incorporan dependencias nuevas. El PE sin firma mide 20 038 656 bytes. Su SHA-256 es `B7458CE2C0DDB02551F24FFA07866EB5CD75E05094C4D5715F2F974F04B0808C`. El candidato anterior G3 Native Code Review conserva `4D1B77174E69C8FCDD0A6E2077DF9BACB01B94FD64075650420F7DDF3433F34E`. [Build](../../target/g3-ui-integration/build-release.txt) · [Herramientas](../../target/g3-ui-integration/toolchain.txt) · [Manifiesto](../../target/g3-ui-integration/SOURCE-MANIFEST.csv) · [Identidad](../../target/g3-ui-integration/release-identity.json).

Defender informó protección en tiempo real activa antes y después. El examen estándar devolvió 0, informó que no encontró amenazas y el hash posterior coincidió. El ejecutable quedó sin abrir. [Defender antes](../../target/g3-ui-integration/defender-before.json) · [Examen](../../target/g3-ui-integration/defender-scan.txt) · [Defender después](../../target/g3-ui-integration/defender-after.json) · [Verificación posterior](../../target/g3-ui-integration/post-build.json).

**PENDING.** Siguiente verificación de aceptación, contrastar el candidato en Windows x64 independiente según SEC-G1-001. Cuando el hash esté habilitado, probar Hub con dos proyectos, las dos modalidades, el foco del menú junto a ConPTY y la revisión de contexto completo en las dimensiones y DPI del Master Spec. La validación real de OpenCode sigue siendo el hito D. G3-02 y G4 siguen fuera de la ejecución actual.
