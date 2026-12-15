# G2-01 · Storage Engine

**PENDING · 28 pruebas de almacenamiento aprobadas en Windows.** El 11 de diciembre el propietario eligió este equipo para ejecutar las pruebas de G2-01. Defender tenía la protección en tiempo real activa y reportaba cero amenazas activas al consultar. La corrida se limitó al crate de almacenamiento. Quedan pendientes la validación del workspace, el smoke GPUI y un candidato de release conforme al procedimiento de SEC-G1-001. [Resultado final](../../target/g2-01-local-evidence/test-final.txt) · [Incidente](SEC-G1-001-INCIDENT-REPORT.md).

## Archivos y contratos

| Implementación | Contrato |
|---|---|
| `ryftcode-storage/src/lib.rs` y `worker.rs` | `StorageRepository::open_local`, `open`, `shutdown`, `backup` y `recover_backup`. `ProjectRepository`, `WorkspaceRepository`, `SessionRepository` y `SettingsRepository` comparten 32 plazas de cola y devuelven confirmaciones y errores tipados. |
| `ryftcode-storage/src/database.rs` y `migrations/` | Consultas parametrizadas, migraciones independientes por versión, control de revisiones y transacciones de workspace. Proyectos, sesiones, archivo y etiquetas de perfiles. Backup online y recuperación a otra ruta. |
| `ryftcode-storage/src/layout.rs` | DTO JSON v1. Valida tamaño máximo de 128 KiB, profundidad máxima de 5, pestañas, paneles, selección, proporciones finitas e identidades únicas. La base valida las referencias de sesión antes de entregar un snapshot. |
| `ryftcode-storage/src/paths.rs` y `settings.rs` | Rutas de datos locales vía Known Folder; identidad de volumen y archivo; WTF-16LE sin pérdida; lock exclusivo de archivo. TOML v1 tipado, lectura acotada y reemplazo con temporal exclusivo. |
| `ryftcode-app/src/native/workspace.rs` | Abre el almacenamiento en el arranque normal y muestra errores sin bloquear GPUI. Aplica el ancho de la sidebar de los ajustes existentes. El cierre normal espera el drenado. Los modos de prueba de G1 mantienen su ruta de arranque. |

Los ID duraderos usan UUID. La base guarda metadatos de proceso sin PID. Al persistir, `Starting` y `Running` se transforman en `Interrupted`. Recuperar la base o leer el layout no crea procesos. Renderer, `SessionManager` y ConPTY conservan su contrato. La restauración visual y la edición de preferencias corresponden a G2-03 y G2-08.

## Esquema SQL

| Tabla | Clave y relaciones |
|---|---|
| `schema_migrations` | Versión como clave primaria y UTC de aplicación. |
| `projects` | UUID, etiqueta, ruta de presentación y `directory_identity` opcional con unicidad. |
| `workspaces` | UUID y `selected_project_id` opcional con `ON DELETE SET NULL`. |
| `agent_profiles` | UUID y etiqueta única por proveedor. Sin ejecutable, argv ni variables de entorno en este esquema. |
| `sessions` | UUID. `workspace_id` obligatorio con `ON DELETE CASCADE`. Proyecto y perfil opcionales con `ON DELETE SET NULL`. Estados, fechas y ruta de trabajo acotados. |
| `workspace_layouts` | Clave y FK a `workspaces` con `ON DELETE CASCADE`. Versión, revisión y JSON validado. |
| `archived_sessions` | UUID de sesión original y snapshot independiente. Las referencias de proyecto y perfil son metadatos históricos opcionales. |

La migración 001 crea las siete tablas. La 002 agrega índices por workspace y fecha, proyecto y fecha, último acceso a proyecto y fecha de archivo. El lock de sistema tiene el mismo ciclo de vida que el worker de la raíz. SQLite verifica `foreign_keys`, WAL y `busy_timeout` de 3 s. Una versión futura se detecta en la apertura de lectura previa al cambio de modo de journal. [DDL 001](../../crates/ryftcode-storage/src/migrations/001_initial.sql) · [DDL 002](../../crates/ryftcode-storage/src/migrations/002_repository_indexes.sql) · [Contrato](../g2-storage.md).

La base activa y sus sidecars se preservan ante corrupción. Las copias consistentes se crean con la API de SQLite; el worker mantiene cinco copias administradas y comunica errores de retención. Una restauración se guarda con nombre independiente en `backups/` para adopción explícita. Los perfiles de G2-01 guardan sólo etiquetas. El esquema y el TOML no incluyen campos de credenciales, argumentos libres, ambiente de proveedor, conversaciones o scrollback.

## Dependencias y comprobaciones estáticas

- `rusqlite 0.44.0` con `bundled` y `backup`, sin features predeterminadas. Fija SQLite al grafo de compilación y permite backups consistentes. Las seis entradas de registro nuevas son `rusqlite`, `libsqlite3-sys`, `fallible-iterator`, `fallible-streaming-iterator`, `pkg-config` y `vcpkg`. Sus checksums coinciden con los metadatos públicos de crates.io. [Manifiesto de rusqlite](https://docs.rs/crate/rusqlite/0.44.0/source/Cargo.toml).
- Se reutilizan versiones ya registradas de `async-channel`, `serde`, `serde_json`, `toml`, `uuid`, `tracing`, `thiserror`, `tempfile` y `windows-sys`. No se incorpora un runtime Tokio al motor. El lockfile fue actualizado a partir del índice y sus referencias fueron comprobadas con un lector TOML. Queda pendiente validarlo con el resolvedor de Cargo y auditar el grafo efectivo.
- La comprobación estática parseó Cargo.lock y los manifiestos, verificó las referencias de 606 pares paquete/versión y reconstruyó el SHA-256 exacto del lockfile de G1 al retirar sólo las nuevas entradas y la dependencia local añadida a la aplicación. También contó siete tablas, cuatro índices y 26 pruebas escritas. [Salida estática](../../target/g2-01-static-checks.txt).
- `rustfmt --check --edition 2024` dio código 0 para las fuentes del crate y el módulo GPUI editado. Se usaron el formateador y su DLL extraídos de archivos de Rust cotejados por SHA-256 con las publicaciones oficiales de la versión fijada. [Salida de rustfmt](../../target/g2-01-rustfmt-result.txt).

## Pruebas, resultados y deuda

### Integración final preparada en código

- El cierre de GPUI espera al trabajo de apertura de SQLite pendiente. Después vuelve a consultar el repositorio publicado en el workspace y espera el drenado antes de cerrar la ventana. Esto cubre la carrera entre el arranque de almacenamiento y la confirmación de cierre.
- Una prueba de compatibilidad construye con `WorkspaceManager` un árbol real de 32 sesiones en una pestaña, con hojas a profundidad cinco y ambos ejes de división. Después proyecta el árbol a `LayoutSnapshot` y comprueba el ciclo JSON dentro del límite de 128 KiB. La única arista nueva en `Cargo.lock` es hacia `ryftcode-core` para pruebas de almacenamiento.
- La prueba `writer_process` arranca un proceso hijo con un repositorio real y raíz temporal. El padre comprueba `WriterBusy` mientras el hijo tiene el bloqueo y reabre la misma raíz después del cierre del hijo. El helper del hijo se selecciona explícitamente y las esperas están acotadas. [Prueba](../../crates/ryftcode-storage/tests/writer_process.rs).
- La saturación de 32 operaciones, las confirmaciones, el drenado y la recuperación tienen cobertura en la corrida histórica de almacenamiento. El smoke del flujo de arranque y cierre con GPUI, errores visibles y regresiones de SessionManager, ConPTY, Alacritty y G1-UI sigue pendiente.

Los modos históricos de smoke omiten `open_storage`. La comprobación GPUI de G2-01 requiere arrancar el candidato en modo normal desde el usuario de pruebas del Windows separado. Preparar allí un ancho de sidebar distinto del predeterminado permite comprobar la carga de TOML. Arrancar también con TOML inválido permite observar el error visible y la conservación del archivo. Cerrar por la ruta normal con una sesión activa y reabrir la misma raíz permite comprobar el drenado y la liberación del bloqueo. Los modos históricos de smoke conservan su función de regresión de terminal e interfaz.

**Estado PENDING.** El propietario limitó la autorización local a las 28 pruebas históricas de almacenamiento. Estas modificaciones tienen revisión estática. Quedan por ejecutar las dos pruebas nuevas, las comprobaciones del workspace y el smoke. Esta etapa no produjo un candidato release ni SHA-256 de distribución. SEC-G1-001 conserva la detección de Brave y el examen interrumpido. [Seguimiento de Defender](SEC-G1-001-INCIDENT-REPORT.md#eventos-y-estado-de-defender).

### Corrida local del 11 de diciembre de 2026

`cargo test -p ryftcode-storage --locked --offline` registró 28 PASS, cero FAIL y cero pruebas omitidas. Incluye la reapertura de 20 sesiones, migraciones, WAL, control de escritura, backup y recuperación. La primera compilación reveló una comparación de `Result` que requería `PartialEq` para `PathError`. El test ahora compara la ruta decodificada. Se ajustó también la lectura UTF-16LE para usar `as_chunks`, preservando el rechazo de bytes impares. Pasaron Clippy del crate con todos sus targets y `cargo fmt --all -- --check`. Cargo resolvió el índice con `--locked` y la corrida final fue offline. [Pruebas](../../target/g2-01-local-evidence/test-final.txt) · [Códigos de salida](../../target/g2-01-local-evidence/exit-codes.txt).

### Seguimiento anterior a la corrida local

La revisión independiente de QA identificó que `integrity_check` y el conteo de tablas admitían una base íntegra en disco cuyo esquema o relaciones habían sido alterados. La apertura de lectura previa a habilitar WAL y la validación de backups comparan ahora los objetos SQL con el esquema generado a partir de las migraciones del repositorio. Comprueban además las claves foráneas. La carga de layouts verifica también proyectos referenciados y limita la lectura a 32 sesiones válidas por workspace, como el runtime de G1.

Se agregaron dos pruebas. Una comprueba que los esquemas alterados y las referencias huérfanas se rechazan preservando el archivo. La otra guarda y reabre 20 sesiones repartidas en cinco pestañas con splits anidados, con orden y selecciones intactos y estados históricos `Interrupted`. Quedan 28 pruebas declaradas, con cero ejecutadas en esta etapa. La segunda revisión estática comprobó las firmas Win32 y APIs de dependencias. La compilación Windows queda pendiente. [Resultado estático y hash](../../target/sec-g1-001-evidence/g2-01-continuation-static.txt) · [Formato de fuentes](../../target/sec-g1-001-evidence/g2-01-continuation-format.txt).

Se contrastaron los seis archivos `.crate` publicados con los SHA-256 del índice y del lockfile. Se revisaron los manifiestos y las APIs de `rusqlite` usadas en backups y migraciones. `cargo audit` y `cargo deny` siguen pendientes para el grafo efectivo. [Verificación de archivos](../../target/g2-01-registry-review/checksums.json) · [Inspección de dependencias](../../target/g2-01-registry-review/source-inspection.txt).

**Bloqueo de ejecución.** Defender registró el examen como interrumpido y puso en cuarentena una detección Grave en la caché de Brave durante esa corrida. La consulta posterior mostró cero amenazas activas. Esta sesión carece de un entorno independiente autorizado. La alternativa sigue siendo un equipo Windows x64 separado o una VM limpia sobre otro anfitrión confiable, con Defender activo y compilación como usuario estándar. El inventario local permite verificar la copia de fuentes una vez autorizado su traslado. Se conservan la cuarentena y el lockfile. [Incidente y evidencia de Defender](SEC-G1-001-INCIDENT-REPORT.md#eventos-y-estado-de-defender) · [Inventario](../../target/sec-g1-001-evidence/g2-01-reviewed-source-sha256.txt).

| Cobertura | Estado |
|---|---|
| Base nueva, migración anterior y rollback, versión futura, FK, reapertura | PASS |
| Exclusión de escritor, cola, escrituras concurrentes y cierre con escrituras aceptadas | PASS |
| Proyectos, rutas Windows, alias, borrado de registro sin borrado de archivos | PASS |
| Archivo, proceso histórico, layouts corruptos o fuera de límites, conflicto de revisión | PASS |
| Reapertura de 20 sesiones y rechazo de esquema alterado o FK huérfanas | PASS |
| TOML inválido, reemplazo fallido, esquema de privacidad, base corrupta, backup y recuperación | PASS |
| `rustfmt --check` directo sobre el alcance editado | PASS |
| `cargo fmt` de workspace, `check`, Clippy y tests de almacenamiento | PASS |
| `check`, `clippy`, `test` del workspace, build release, audit, deny y smoke GPUI | NOT TESTED |

Las pruebas de almacenamiento usaron raíces temporales y datos ficticios. Queda verificar la exclusión entre procesos reales y completar el smoke GPUI, las regresiones G0/G1 y la revisión de seguridad de un candidato antes de aceptar G2-01. [Aceptación G2](G2-MANUAL-ACCEPTANCE.md).
