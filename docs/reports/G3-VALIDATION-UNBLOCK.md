# G3 · Preparación de la validación Windows independiente

**13 de diciembre de 2026 · PENDING.** El kit y el paquete actual permiten preparar el contraste. El equipo disponible es el anfitrión ya usado y el contexto Docker observado es Linux. Sigue faltando un Windows x64 independiente autorizado con Defender. SEC-G1-001 permanece **OPEN** y la integración real de OpenCode sigue **BLOCKED**. [Protocolo de laboratorio](../windows-validation-lab.md) · [Incidente](SEC-G1-001-INCIDENT-REPORT.md).

## Procedencia

El repositorio local tiene la rama inicial `main`, sin commit e índice sin archivos versionados. Git presenta los archivos del proyecto como no rastreados. La procedencia de esta entrega se fija mediante un inventario SHA-256 del contenido actual, con paths relativos y tamaños, y una comparación de entradas con el manifiesto del release anterior. No se asignó autoría Git a esas diferencias. El inventario no tiene firma y requiere revisión y anclaje por un canal independiente antes de compilar conforme a SEC-G1-001.

El ZIP histórico `target/g3-opencode-independent/g3-opencode-source-8f6530f9.zip` conserva SHA-256 `F4EA291FBD6AFE6B2D910711E8D8C3592936E5FA299395C1FEAD031453D6ED40`. El snapshot nuevo usa los archivos de fuentes, dependencias locales, assets, fixtures y documentación que corresponden al trabajo actual. El contenido ejecutable del equipo, perfiles, sesiones, bases de datos, cachés y evidencia visual histórica quedan fuera del paquete. La copia permanece local.

| Artefacto | SHA-256 |
|---|---|
| [ZIP de fuentes actuales](../../target/g3-validation-unblock/current-snapshot/ryftcode-g3-current-sources.zip) | `3A31A92C83CD5B068E48778331E4A6C3631EDF7092DCEDDC592D52B73BB9C597` |
| [Manifiesto de entradas](../../target/g3-validation-unblock/current-snapshot/SOURCE-MANIFEST.csv) | `DC0FFAE120AE22E3789514A4797FC0CE33DD0D5BFDEF4E0CD101DA0AB238F315` |
| [Cargo.lock](../../Cargo.lock) | `EEDD7303771F3691AAADE63CAF113077CD3B6E750370A4C629722C65BEA85E06` |

Se extrajo el ZIP y se verificaron las 152 entradas contra el manifiesto. La comparación con las 122 entradas históricas identifica cinco archivos Rust modificados y 30 entradas añadidas al paquete. Los cinco archivos son el adaptador, el transporte, el contrato de agente, la UI de conversación y el render Markdown. La comparación distingue contenido del paquete respecto al release anterior. Git carece de una revisión inicial que permita atribuir cambios. [Identidad](../../target/g3-validation-unblock/current-snapshot/SNAPSHOT-IDENTITY.json) · [Cambios de entradas](../../target/g3-validation-unblock/current-snapshot/SOURCE-COMPARISON.csv).

## Resultados comprobados

| Comprobación | Estado | Evidencia |
|---|---|---|
| Formato, regresión dirigida de Markdown y Clippy estricto de la app | PASS | Los tres comandos devolvieron 0. Se mantuvieron las evidencias históricas de 91 pruebas principales y cuatro optativas. [Formato](../../target/g3-validation-unblock/fmt.txt) · [Prueba nueva](../../target/g3-validation-unblock/markdown.txt) · [Clippy](../../target/g3-validation-unblock/clippy.txt) |
| Scripts y bloqueos previos a ejecución | PASS | Nueve scripts sin errores sintácticos. Preflight, build y pruebas devolvieron 1 al faltar sus confirmaciones, como se esperaba. [Resultados](../../target/g3-validation-unblock/kit-gates.txt) |
| Verificador y colección local | PASS | Rechazo de SHA incorrecto, archivos añadidos, ausentes y alterados. La colección rechazó incluir un archivo fuera de la lista de evidencia. [Pruebas](../../target/g3-validation-unblock/kit-selftest.txt) |
| Fixture local de junction para el verificador | BLOCKED | Windows devolvió acceso denegado al crear la junction de prueba. La matriz del invitado mantiene junction y enlace simbólico como casos separados. [Pruebas](../../target/g3-validation-unblock/kit-selftest.txt) |
| Preflight completo, compilación independiente e inspección PE de un nuevo candidato | BLOCKED | Pendientes del anfitrión confiable y autorizado y de verificar la procedencia antes del build. |
| OpenCode ACP real y evidencia visual | BLOCKED | Pendientes de cumplir SEC-G1-001, autorización de ejecución y comprobación de los permisos efectivos. |

## Desarrollo independiente

- Markdown nativo conserva una cerca como cierre sólo si coincide con el carácter y la longitud mínima del delimitador y la línea contiene exclusivamente el delimitador. El render también limita a 128 las filas agrupadas en una tabla. Esto mantiene la presentación pasiva y acota la cantidad de elementos por tabla.
- La revisión de `AgentAdapter` conserva estados tipados, capacidades opcionales y backpressure. La preparación de contratos G3-05b y G3-07 preserva la secuencia del ADR. [Contratos](../g3-review-contracts.md) · [ADR 0005](../adr/0005-g3-conditioned-transition.md).
- v0.3 es la versión objetivo de producto. Los crates Cargo siguen en 0.1.0, incluida la versión técnica del cliente que se informa en ACP. Cambiar la versión de paquete requerirá revisar dependencias internas con versiones exactas, el PE y el lockfile en una entrega coordinada. El paquete de validación se identifica por manifiesto y hash. La publicación, el tag y la versión estable siguen pendientes del gate.

## Próximo gate

El contraste requiere dos construcciones independientes y revisadas. Tras satisfacer SEC-G1-001, abrir el hash autorizado en el invitado sin credenciales y con red aislada. La matriz incluye trece escenarios y un enlace simbólico separado de la junction. Las aprobaciones positivas permanecen deshabilitadas. El handshake, consulta externa y capturas dependen de las autorizaciones correspondientes. G3-02 sigue después del hito vertical de OpenCode. G4 queda fuera del alcance. [Matriz efectiva](G3-OPENCODE-LIVE-INTEGRATION.md#matriz-de-política-efectiva) · [Laboratorio](../windows-validation-lab.md).

## Compilación local autorizada

**13 de diciembre de 2026.** Se compiló el snapshot de 152 entradas en Windows x64 con Rust y Cargo 1.100.1. `cargo build --workspace --release --locked --offline --target x86_64-pc-windows-msvc --jobs 4` devolvió 0 en 269.4 s. El ejecutable sin firma mide 19 170 304 bytes. Su SHA-256 es `B71F729476FFE28591159CF27107861E8B49C1DE34AACD255A8CA6621D8F5C5D`. Las entradas coincidieron con el manifiesto antes y después de compilar. [Build](../../target/g3-current-local-release/evidence/build.log) · [Identidad](../../target/g3-current-local-release/evidence/release-identity.json).

Defender informó protección en tiempo real activa antes y después. El examen del archivo devolvió 0 e informó que no encontró amenazas. El hash coincidió después del examen. El candidato sigue sin abrir y su contraste independiente permanece **BLOCKED**. [Defender antes](../../target/g3-current-local-release/evidence/defender-before.json) · [Examen](../../target/g3-current-local-release/evidence/defender-scan.log) · [Defender después](../../target/g3-current-local-release/evidence/defender-after.json) · [Verificación final](../../target/g3-current-local-release/evidence/post-build.json).
