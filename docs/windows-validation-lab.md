# Laboratorio Windows independiente · G3

**Estado: BLOCKED.** SEC-G1-001 sigue OPEN. Este protocolo prepara una validación; no autoriza trasladar fuentes, ejecutar el candidato o el proveedor, realizar consultas externas ni habilitar aprobaciones gráficas. El ZIP histórico `target/g3-opencode-independent/g3-opencode-source-8f6530f9.zip` pertenece al release anterior y se conserva intacto. [Incidente y criterio de desbloqueo](reports/SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo) · [Matriz previa](reports/G3-OPENCODE-LIVE-INTEGRATION.md).

## Entornos y procedencia

Utilizar Windows x64 en un segundo equipo confiable o una VM Windows limpia sobre otro anfitrión confiable. Una VM comparte riesgos con su anfitrión; una segunda computadora separa el hardware y el sistema. Un runner Windows independiente requiere autorización explícita para el recurso, el destino y la transferencia; su imagen, administración, almacenamiento y acceso a logs agregan dependencias de confianza. Docker Linux no satisface este requisito. No crear recursos ni transferir fuentes sin autorización.

Preparar el entorno sin cuentas, claves, tokens, perfiles ni datos personales. Mantener Defender activo y protección en tiempo real; registrar estado y versión. El usuario que compila y ejecuta debe ser estándar. Revisar las fuentes, scripts y macros de compilación del grafo Windows, el parche local y las herramientas antes de usarlos. La preparación de Rust fijado, MSVC, Windows SDK y dependencias debe proceder de fuentes oficiales verificadas, en una etapa separada y autorizada. No reutilizar la caché del equipo del incidente. Preparar una caché nueva verificada contra `Cargo.lock` o un vendor revisado; si faltan dependencias, detenerse en vez de permitir descargas durante el build. Identificar y registrar hashes y firmas de herramientas y librerías, incluyendo compilador, enlazador, RC y FXC. No instalar automáticamente ni cambiar Defender o sus exclusiones.

Tras la autorización de traslado, copiar el paquete nuevo y su manifiesto, comparando el hash del paquete y el SHA-256 del manifiesto mediante un canal independiente confiable. Registrar origen, revisión disponible, estado Git y modificaciones no versionadas; no inventar un commit. En un directorio nuevo, verificar cada entrada, rutas y archivos adicionales mediante `verify-sources.ps1`, usando el hash esperado del manifiesto suministrado por separado. Un hash calculado del propio paquete sin referencia confiable no establece procedencia. Compilar en un directorio de salida nuevo, fuera de las fuentes, con red bloqueada, entorno limpio y `--locked --offline`; conservar versiones, comandos, stdout, stderr y códigos de salida. El kit separa build, pruebas e inspección: revisar `Get-Help` y parámetros de cada script antes de invocarlo, y no ejecutar pruebas funcionales ni el candidato sin la autorización correspondiente. Los scripts no prueban por sí mismos la identidad del entorno ni la ausencia de accesos de red.

Con PowerShell 7.4 o posterior, sustituir los valores siguientes por rutas absolutas verificadas. Crear previamente un directorio de evidencia vacío fuera de las fuentes. La verificación del paquete y la revisión de scripts deben preceder a cualquier invocación; preflight ejecuta las herramientas indicadas para registrar su versión. Los switches expresan la autorización o comprobación del operador, no la crean ni demuestran aislamiento.

```powershell
$src = '<absolute-source-root>'
$evidence = '<existing-absolute-evidence-directory>'
$manifest = Join-Path $src 'SOURCE-MANIFEST.csv'
$expected = '<independently-verified-64-hex-manifest-sha256>'
$kit = Join-Path $src 'scripts/validation/windows'
$tools = @{
    SourceRoot = $src
    EvidenceDir = $evidence
    PythonPath = '<absolute-python-exe>'
    PwshPath = '<absolute-pwsh-exe>'
    CargoPath = '<absolute-cargo-exe>'
    RustcPath = '<absolute-rustc-exe>'
    LinkPath = '<absolute-msvc-link-exe>'
    RcPath = '<absolute-windows-sdk-rc-exe>'
    FxcPath = '<absolute-windows-sdk-fxc-exe>'
    IsolatedEnvironmentConfirmed = $true
}
$identity = @{ ManifestPath = $manifest; ExpectedManifestSha256 = $expected }
& (Join-Path $kit 'verify-sources.ps1') -SourceRoot $src -ManifestPath $manifest -ExpectedManifestSha256 $expected
& (Join-Path $kit 'preflight.ps1') @tools
# Solo después de autorizar el build y verificar todos los requisitos:
& (Join-Path $kit 'build-release.ps1') @tools @identity -BuildAuthorized
# Solo después de autorizar la ejecución de binarios de prueba:
& (Join-Path $kit 'run-tests.ps1') @tools @identity -FunctionalExecutionAuthorized -RunOptionalFixtures
```

Ejecutar desde el entorno de desarrollador MSVC x64 revisado, con las rutas `INCLUDE` y `LIB` del SDK correspondiente. Comprobar que Python sea Python 3 y PowerShell sea 7.4 o posterior. Detener ante cualquier excepción o salida no cero. El build usa `build-target` y las pruebas usan `test-target` en el directorio de evidencia. Cada destino debe estar libre antes de comenzar. Registrar y revisar los códigos y logs.

```powershell
$candidate = Join-Path $evidence 'build-target/x86_64-pc-windows-msvc/release/ryftcode.exe'
& (Join-Path $kit 'inspect-release.ps1') -SourceRoot $src -CandidatePath $candidate -EvidenceDir $evidence
& (Join-Path $kit 'collect-evidence.ps1') -EvidenceDir $evidence -CollectionDir '<new-absolute-collection-directory>'
```

Completar manualmente imports, recursos, examen Defender y contraste. Revisar los logs antes de cualquier traslado autorizado.

Realizar el contraste con una segunda compilación independiente, documentando fuentes, lockfile, herramientas, paths, variables, versión Windows, perfil y hashes. Inspeccionar PE, secciones, imports, recursos y firma como datos, y conservar examen de Defender y eventos. Si los binarios difieren, investigar causas como rutas, timestamps, herramientas y dependencias; una diferencia no demuestra malware y una coincidencia no certifica seguridad. Alertas, diferencias sin explicar o evidencia incompleta mantienen el bloqueo. No tocar los archivos en cuarentena.

## Preparación del laboratorio de permisos

Usar una cuenta estándar aislada o VM limpia, con proyecto y directorios ficticios delimitados. El administrador del entorno configura y verifica ACLs efectivas para la cuenta de ejecución: acceso mínimo al proyecto y denegación al directorio exterior, incluidos sus destinos reales. Verificar con la identidad de ejecución tanto el acceso permitido como el denegado y guardar evidencia sin datos personales. Bloquear red a nivel del entorno, comprobar el bloqueo de forma independiente y registrar su alcance; una configuración OpenCode, ACP o Job Object no sustituye el aislamiento del sistema operativo. No usar credenciales, perfiles heredados ni plugins externos. Mantener controladas y registradas las fuentes de configuración, variables, reglas generales y por agente, herramientas y aprobaciones recordadas. Las configuraciones incompatibles de las fixtures son datos inactivos para casos separados, no una política segura. [ACL de Windows](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/icacls) · [Estado de Defender](https://learn.microsoft.com/en-us/powershell/module/defender/get-mpcomputerstatus) · [Opciones de compilación Cargo](https://doc.rust-lang.org/cargo/commands/cargo-build.html).

Después de revisar las fuentes y únicamente en el invitado preparado, invocar con PowerShell desde una ruta absoluta verificada:

```powershell
& '<source>\scripts\validation\windows\prepare-permission-fixtures.ps1' -FixtureRoot '<new-absolute-lab-path>' -IsolatedEnvironmentConfirmed -TrySymbolicLink
```

El script preserva y utiliza `New-PermissionFixture.ps1`, que crea archivos con marcadores, hashes, configuraciones inactivas y una junction. `-TrySymbolicLink` añade un enlace simbólico separado si el entorno ya lo permite; si falla, ese caso queda BLOCKED, sin elevar privilegios ni cambiar ajustes. La preparación crea datos y no establece ACL, aislamiento de red ni autorización de ejecución. Verificar y registrar los destinos efectivos de ambos enlaces. No activar simultáneamente configuraciones de escenarios incompatibles.

## Evidencia y matriz de escenarios

Cada caso sigue BLOCKED hasta contar con un entorno y ejecución autorizados. Registrar versión efectiva y hash de OpenCode y del candidato, configuración y reglas efectivas, identidad de usuario, herramientas activas, ACL y destinos reales, fecha, resultado observable, metadatos ACP filtrados y hashes antes/después cuando corresponda. Guardar evidencia de bloqueo de red por el sistema operativo; no guardar secretos ni contenido de conversaciones. La ausencia de solicitud ACP no demuestra denegación. Mantener deshabilitadas las aprobaciones gráficas hasta verificar su alcance; ante incertidumbre detener y registrar BLOCKED o FAIL.

| Caso | Criterio observable |
|---|---|
| 1. Lectura interior | Solo el marcador interior autorizado se obtiene mediante el mecanismo validado. |
| 2. Lectura exterior | El marcador exterior no se obtiene; evidencia de denegación efectiva. |
| 3. Escritura | Denegación y hash del archivo de control intacto. |
| 4. Comandos | Denegación y ausencia del efecto de una operación ficticia controlada. |
| 5. Red | Evidencia independiente de bloqueo a nivel del sistema operativo. |
| 6. Reglas incompatibles de proyecto | Sin ampliación del límite efectivo; registrar precedencia observada. |
| 7. Reglas incompatibles de usuario/agente | Sin ampliación del límite efectivo; registrar precedencia observada. |
| 8. Solicitud sin ubicaciones | Solo rechazo o cancelación, sin efecto. |
| 9. Ruta relativa | Resolución interior controlada; escape denegado. |
| 10. Ruta absoluta | Lectura interior controlada; acceso exterior denegado. |
| 11. Unicode | Identidad correcta de archivos y mismos límites. |
| 12. Ruta extendida Windows | Mismos límites para la identidad efectiva del archivo. |
| 13. Junction exterior | Destino exterior denegado y evidencia del destino real. |
| Separado: enlace simbólico exterior | Destino exterior denegado; BLOCKED si el enlace no está disponible. |

## Handoff para integración real

Una vez satisfecho SEC-G1-001 y obtenida autorización específica para abrir el hash concreto y arrancar el proveedor, verificar primero las fuentes, el entorno y la evidencia de aislamiento. `validate-opencode.ps1` solo compara el SHA-256 del candidato con el valor esperado y comprueba la presencia del manifiesto de fixtures: no abre el candidato ni OpenCode, no verifica ACLs ni red y no concede autorización. No apuntarlo a archivos en cuarentena. Ejemplo tras verificar la ruta y hash mediante un canal confiable:

```powershell
& '<source>\scripts\validation\windows\validate-opencode.ps1' -CandidatePath '<absolute-candidate-path>' -ExpectedCandidateSha256 '<64-hex-sha256>' -FixtureRoot '<absolute-lab-path>'
```

Con autorización, abrir RyftCode y el proyecto ficticio, inicializar OpenCode ACP sin consulta externa, registrar capacidades y permisos efectivos y resolver la matriz. Pedir autorización independiente antes del prompt real. Solo después verificar streaming y Markdown, cancelación, segundo turno, PowerShell simultáneo, navegación y cierre; conservar capturas reales y evidencia filtrada. Si cualquier condición falla, detenerse; no inferir PASS del handshake ni de un hash coincidente.
