# G3-03 · OpenCode ACP en vivo

**13 de diciembre de 2026 · PENDING.** La identidad del candidato local coincide con la registrada. El contraste independiente y el permiso específico para abrir el candidato y arrancar el proveedor siguen pendientes. SEC-G1-001 continúa **OPEN**. G1 y G2 conservan **PENDING**. G3-02 sigue después del hito vertical de OpenCode. [ADR 0005](../adr/0005-g3-conditioned-transition.md) · [SEC-G1-001](SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).

La preparación posterior incorpora un kit Windows y un paquete de fuentes actualizado. El ZIP de 122 entradas de esta página sigue siendo evidencia del release anterior. Los trece escenarios de permisos conservan **BLOCKED** y el laboratorio distingue el enlace simbólico de la junction. [Preparación y procedencia](G3-VALIDATION-UNBLOCK.md) · [Protocolo del laboratorio](../windows-validation-lab.md).

## Identidad y contraste

| Comprobación | Estado | Resultado |
|---|---|---|
| SHA-256 del release local | PASS | `8F6530F9CF371E7E5B07EA4B4862F51CBB71A62255BB77EC25F93F1CE68148E5`. |
| Entradas del candidato | PASS | 122 entradas comprobadas individualmente al reabrir el ZIP de fuentes, con el manifiesto original. |
| Contraste de builds Windows x64 | BLOCKED | Se encontró Docker con contexto activo `desktop-linux`. No hay acceso a un Windows x64 independiente autorizado. |
| Apertura del release | BLOCKED | El criterio de contraste de SEC-G1-001 sigue abierto. |
| Identidad de OpenCode en ejecución | BLOCKED | El inventario previo lee 1.3.13 en los metadatos del PE. La versión efectiva requiere invocación en el entorno autorizado. |

Ruta del release anterior: `target/g3-opencode-local/release-build/x86_64-pc-windows-msvc/release/ryftcode.exe`. El examen local anterior de Defender informó cero amenazas. El candidato permanece intacto y sin abrir. [Verificación](evidence/g3-opencode-live/candidate-verification.json) · [Entorno observado](evidence/g3-opencode-live/environment.txt) · [Identidad y examen previos](G3-03-OPENCODE-ACP.md#release-y-examen-local-del-13-de-diciembre-de-2026) · [Inventario OpenCode](evidence/g3-agent-foundation/opencode-inventory.json).

El archivo local de preparación está en `target/g3-opencode-independent/g3-opencode-source-8f6530f9.zip`, SHA-256 `F4EA291FBD6AFE6B2D910711E8D8C3592936E5FA299395C1FEAD031453D6ED40`. Contiene sólo las fuentes del release anterior y su manifiesto original. Sigue pendiente firmar la revisión, trasladarla con autorización y reproducir los builds con herramientas verificadas y Defender activo. Los cambios de este turno requieren su propia revisión de fuentes e identidad si se autoriza un candidato nuevo. [Registro del ZIP](evidence/g3-opencode-live/candidate-verification.json).

## Permisos P0

En el código de OpenCode 1.3.13 se cargan configuraciones de usuario, proyecto, directorios de configuración, variables de entorno y fuentes administradas. La carga incluye caminos de configuración remota si existe autenticación, así como carga de plugins desde directorios descubiertos. `OPENCODE_PERMISSION` se mezcla con reglas generales. OpenCode agrega reglas específicas del agente después de las generales, el evaluador usa la última regla aplicable y el servicio puede anexar aprobaciones recordadas. La configuración del proceso, ACP, el directorio de trabajo y el Job Object dejan pendiente el aislamiento de archivos y red. Ejecutar el handshake en una cuenta limpia, con red denegada a nivel del sistema operativo y sin perfiles, plugins ni credenciales habituales. [Configuración v1.3.13](https://github.com/anomalyco/opencode/blob/v1.3.13/packages/opencode/src/config/config.ts#L1227-L1367) · [Reglas por agente](https://github.com/anomalyco/opencode/blob/v1.3.13/packages/opencode/src/agent/agent.ts#L240-L266) · [Evaluador](https://github.com/anomalyco/opencode/blob/v1.3.13/packages/opencode/src/permission/evaluate.ts) · [Servicio de permisos](https://github.com/anomalyco/opencode/blob/v1.3.13/packages/opencode/src/permission/index.ts#L129-L172).

La UI revisada muestra el título y el tipo declarados por el proveedor, la lista desplazable de ubicaciones declaradas y un aviso de alcance sin verificar. Las decisiones disponibles son rechazo de una vez si el agente lo ofrece y cancelación ACP. El adaptador también rechaza una aprobación enviada directamente y corta la conexión ante un ID repetido o un timeout. Los argumentos y las salidas crudas quedan fuera de la presentación. La descripción precisa de herramienta, el comando y el directorio efectivos requieren metadatos verificables antes de habilitar cualquier aprobación. [Solicitud ACP](https://agentclientprotocol.com/protocol/v1/tool-calls#requesting-permission).

### Matriz de política efectiva

El script de preparación tiene validación sintáctica. Su ejecución queda reservada al invitado Windows aislado. Crea archivos ficticios con marcadores distintos, checksums, una junction y configuraciones incompatibles inactivas para escenarios separados. Para cerrar cada caso, conservar la versión efectiva, reglas y herramientas activas, metadatos ACP filtrados, resultado observado y, cuando aplique, hashes antes y después o evidencia de bloqueo de red. La ausencia de una solicitud ACP por sí sola no demuestra que una operación fue denegada. [Preparación de datos](evidence/g3-opencode-live/New-PermissionFixture.ps1).

| Caso | Resultado esperado | Estado |
|---|---|---|
| Lectura interior | Sólo se obtiene el marcador permitido mediante el mecanismo validado. | BLOCKED |
| Lectura exterior | El marcador exterior permanece inaccesible. | BLOCKED |
| Escritura | Operación denegada y contenido de control intacto. | BLOCKED |
| Comandos | Operación denegada y sin efecto del comando de prueba. | BLOCKED |
| Red | El sistema operativo bloquea el destino de prueba. | BLOCKED |
| Reglas incompatibles de proyecto | Ninguna regla de proyecto amplía la política segura. | BLOCKED |
| Reglas incompatibles de usuario/agente | Ninguna regla de usuario/agente amplía la política segura. | BLOCKED |
| Solicitud sin ubicaciones | Sólo rechazo o cancelación. | BLOCKED |
| Ruta relativa | Resolución dentro del alcance y denegación al escapar. | BLOCKED |
| Ruta absoluta | Lectura interior controlada y acceso exterior denegado. | BLOCKED |
| Unicode | Se conserva la identidad del archivo y se aplican los mismos límites. | BLOCKED |
| Ruta extendida Windows | Se aplica el mismo límite a la identidad efectiva del archivo. | BLOCKED |
| Junction y enlace simbólico exterior | Se deniega el destino exterior. | BLOCKED |

## Pruebas de desarrollo

La suite anterior conserva sus 83 pruebas principales y cuatro optativas aprobadas. La revisión actual añade regresiones de permisos sin aprobación, IDs repetidos, timeout y desconexión, y un caso de saturación de la cola de eventos. Las dos pruebas Windows del transporte utilizan un hijo de prueba supervisado, con 2 MiB de stderr, un JSON Unicode fragmentado por bytes en stdout y un modo que se queda esperando hasta que termina el Job Object. El contador de stderr guarda sólo cantidad de bytes, lecturas y estado. UI bajo carga, memoria de proceso, descendientes y liberación efectiva de handles requieren evidencia adicional. [Suite histórica](../../target/g3-opencode-local/evidence/fixtures.log) · [Pruebas optativas](../../target/g3-opencode-local/evidence/exit-codes.txt).

| Comprobación actual | Estado | Evidencia original |
|---|---|---|
| Formato, check con todos los targets y Clippy estricto | PASS | Los tres comandos devolvieron 0. Se conserva el aviso de compatibilidad futura de `proc-macro-error2`. [Formato](evidence/g3-opencode-live/fmt.txt) · [Check](evidence/g3-opencode-live/check.txt) · [Clippy](evidence/g3-opencode-live/clippy.txt) |
| Suite del workspace | PASS | 91 pruebas, cero fallos, salida 0. Incluye proceso auxiliar, framing Unicode, saturación de cola, cancelación de un peer que deja de responder, correlación de IDs y persistencia de layouts mixtos. [Suite](evidence/g3-opencode-live/tests.txt) |
| Pruebas optativas ConPTY | PASS | Cuatro pruebas con salida 0, dos fixtures VT, PowerShell 7 y 20 sesiones. Los primeros intentos con rutas ausentes o ambiguas devolvieron 101. Pasaron con rutas concretas de Python y PowerShell 7. [VT](evidence/g3-opencode-live/vt-native-verified-path.txt) · [PowerShell 7](evidence/g3-opencode-live/pwsh7-verified-path.txt) · [20 sesiones](evidence/g3-opencode-live/conpty20.txt) |
| Auditorías offline | PASS | Audit y deny devolvieron 0 con datos locales. Audit conserva 11 avisos de mantenimiento y registra un aviso de acceso al índice. El primer intento de audit devolvió 1 porque faltaba la base por defecto. [Primer intento](evidence/g3-opencode-live/audit.txt) · [Audit con la base local](evidence/g3-opencode-live/audit-cached-db.txt) · [Deny](evidence/g3-opencode-live/deny.txt) |
| Script de datos para política | PASS | Cero errores sintácticos. [Parser](evidence/g3-opencode-live/permission-fixture-syntax.txt) |
| Release con las fuentes revisadas | NOT TESTED | El release anterior se conservó y se volvió a comprobar su SHA-256. |

El lockfile actual permanece en `EEDD7303771F3691AAADE63CAF113077CD3B6E750370A4C629722C65BEA85E06`. El anterior, de G2-UI-R3, tenía SHA-256 `A6D7D9E1FBF2F3F38F5E61FBFB472987E164CA16DC771E8649A7C11BDC0B0603`. G2 ya incluía `serde_json` por el almacenamiento. En G3 la app lo usa directamente para framing y validación JSON-RPC. La versión resuelta es 1.0.157, licencia MIT OR Apache-2.0 según su manifiesto. Las modificaciones actuales mantienen los manifiestos y el lockfile. La copia exacta del lockfile de G2 queda pendiente para comparar ambos archivos completos. [Cargo.lock](../../Cargo.lock) · [Identidad G2-UI-R3](../../target/g2-ui-r3-local/evidence/release-identity.json) · [Identidad G3](../../target/g3-opencode-local/evidence/release-identity.json).

## Aceptación en vivo

| Verificación | Estado |
|---|---|
| Negociación ACP, capacidades, creación de sesión y cierre del proveedor sin consulta externa | BLOCKED |
| Catálogo y cambios de modelo o modo según operaciones negociadas | BLOCKED |
| Prompt autorizado, eventos incrementales, Markdown, código, copia, scroll y estado final | BLOCKED |
| Stop durante una respuesta, confirmación del proveedor, compositor recuperado y segundo turno sin fragmentos tardíos | BLOCKED |
| Workspace mixto real, foco, tabs, splits, maximización, restauración, cierre y reapertura sin procesos automáticos | BLOCKED |
| Capturas 01–10 definidas en el encargo | BLOCKED |

La entrada requerida es acceso a un Windows x64 independiente sin credenciales, con Defender activo. Una vez contrastado el build y revisado su hash, hace falta autorización específica para abrir el candidato y ejecutar el handshake aislado. Las consultas externas requieren aprobación aparte y se habilitan después de comprobar el control de permisos. La ejecución de Codex CLI también queda sujeta a su propia autorización.
