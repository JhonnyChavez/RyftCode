# G2-01 · Contrato SQLite y TOML

**Implementación estática · validación pendiente.** `StorageRepository` posee un worker con una conexión de escritura y una cola de 32 operaciones. Los repositorios comparten esa cola y las confirmaciones son asíncronas. Una cola llena o cerrada produce un error explícito. El cierre impide nuevos envíos y vacía las operaciones aceptadas antes de liberar el bloqueo. El arranque normal de GPUI abre el almacenamiento fuera del hilo gráfico y carga el ancho de la sidebar de TOML. [Informe de implementación](reports/G2-01-STORAGE-REPORT.md).

## Rutas y recuperación

| Ruta relativa a `%LOCALAPPDATA%\RyftCode\` | Uso |
|---|---|
| `data/ryftcode.db` | Datos mutables, migraciones y snapshots de layout. |
| `config/settings.toml` | Preferencias editables con versión de formato. |
| `backups/` | Copias SQLite consistentes y bases recuperadas en rutas nuevas. |
| `logs/` | Diagnóstico local según las preferencias de privacidad. |
| `cache/` | Datos reconstruibles. |

Resolver la raíz mediante el mecanismo de datos locales de Windows y admitir una raíz temporal inyectada en pruebas. Si falla la resolución, mostrar el error y evitar un fallback silencioso al directorio de trabajo. Proteger la única instancia escritora mediante un lock de sistema que se libera al cerrar el proceso. Abrir la conexión con `foreign_keys=ON`, espera acotada y WAL en almacenamiento local compatible. Verificar los valores efectivos al abrir. Aplicar cada migración y su entrada en `schema_migrations` en una transacción. Una base con versión futura se conserva y abre como incompatible.

La versión SQLite actual es 2. La versión 1 crea las tablas y la versión 2 incorpora los cuatro índices de consulta. La numeración de SQLite es independiente de las versiones JSON y TOML, ambas en 1. [Migración 001](../crates/ryftcode-storage/src/migrations/001_initial.sql) · [Migración 002](../crates/ryftcode-storage/src/migrations/002_repository_indexes.sql).

El TOML se valida antes de aplicarlo. La escritura prepara un temporal exclusivo en el mismo directorio y reemplaza el destino después de vaciar el temporal. Ante corrupción SQLite, la recuperación crea una base en una ruta nueva desde una copia validada. El original se conserva. Las copias usan la API de backup de SQLite y se conservan hasta cinco copias administradas. Los archivos recuperados se nombran aparte. Una copia correcta con un error de retención informa ese error al llamador.

## Esquema lógico inicial

Los identificadores persistentes se guardan como UUID canónicos, con mapeo a los ID de ejecución de core. Los timestamps usan UTC. Las operaciones se parametrizan y las FK, restricciones e índices se cubren con pruebas. Las rutas deben admitir representación de Windows sin pérdida. Conservar una ruta de presentación y una identidad canónica de directorio cuando el sistema la pueda comprobar.

| Tabla | Claves y datos |
|---|---|
| `schema_migrations` | Versión entera primaria y fecha aplicada. Se modifica en la misma transacción que el esquema. |
| `projects` | UUID, nombre, ruta, identidad canónica cuando esté disponible, creación, último acceso y archivo opcional. Índice único de identidad para proyectos reconocidos. |
| `workspaces` | UUID, proyecto seleccionado opcional, fecha de actualización. Los proyectos abiertos se conservan como parte del estado versionado de la distribución. |
| `agent_profiles` | UUID, proveedor, etiqueta y timestamps. La configuración de lanzamiento se queda fuera de SQLite en G2-01. |
| `sessions` | UUID, workspace, proyecto y perfil opcionales, tipo, proveedor, nombre, directorio de trabajo, creación, fin y código de salida opcionales, estado observado. Los PID sólo existen en memoria. |
| `workspace_layouts` | Workspace como FK y clave primaria, versión de esquema, revisión incremental, payload JSON de hasta 128 KiB y fecha de actualización. El guardado exige la revisión esperada y transacciona los metadatos de sesión. El payload conserva pestañas ordenadas, árbol de splits, proporciones, selección y estado de sidebar. |
| `archived_sessions` | UUID de sesión original, metadatos históricos de proyecto y perfil, tipo, proveedor, título, ruta de trabajo, fechas y código de salida. Snapshot independiente que sigue siendo legible si se elimina el proyecto del registro. |

Al quitar un proyecto del registro, desvincular referencias opcionales dentro de la misma transacción. Las operaciones de registro e historial carecen de efectos sobre archivos del proyecto. El archivado se limita a sesiones terminadas y nunca copia scrollback ni conversaciones. Si se restaura un registro histórico, crear metadatos de sesión detenida con identidad nueva. El lanzamiento depende de una acción explícita.

Al recuperar layouts, validar la versión, tamaño, profundidad, proporciones finitas, ID únicos, referencias de sesión y selección antes de construir el árbol de core. Si el payload está dañado, abrir una distribución recuperable y conservar el payload original para diagnóstico local. Traducir estados transitorios guardados a sesión interrumpida. La tarea del agente permanece `Unknown`.

## Límites de repositorio y pruebas

| Componente | Responsabilidad |
|---|---|
| `StorageRepository` | Apertura, migraciones, acceso transaccional y errores tipados. |
| `ProjectRepository` | Guardar, listar, archivar y retirar registros de proyectos. Resuelve la identidad de directorio fuera de GPUI. |
| `WorkspaceRepository` | Proyectos asociados, selección y snapshot de layout. |
| `SessionRepository` | Metadatos, archivo y recuperación sin procesos. |
| `SettingsRepository` | Lectura, validación y reemplazo del TOML. |

Pruebas de G2-01 en una raíz temporal. Base nueva, migración desde una versión anterior, fallo inyectado con rollback de esquema y versión, FK activas, escritura concurrente rechazada o acotada, reapertura con persistencia, TOML inválido preservado y DB corrupta sin modificación. Probar rutas con espacios y Unicode desde Windows. Las credenciales se mantienen en el proveedor o almacén seguro, fuera de SQLite, TOML y logs.
