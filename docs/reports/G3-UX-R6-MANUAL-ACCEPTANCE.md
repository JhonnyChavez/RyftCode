# G3-UX-R6 — Aceptación manual Windows x64

Estado inicial **NOT TESTED** para R6. Cada corrida registra hash, revisión, Defender, perfil descartable, hora local, resolución física del cliente y escala efectiva. Conservar capturas reales sin datos privados en `evidence/g3-ux-r6/native/` al disponer de un candidato autorizado. Las propuestas viven en `evidence/g3-ux-r6/concepts/`. [SEC-G1-001](SEC-G1-001-INCIDENT-REPORT.md)

## Escenarios

| ID | Ejecutar con datos de prueba | Resultado esperado | Estado y evidencia |
|---|---|---|---|
| R6-M01 | Abrir Hub desde menú y paleta, seleccionar proyecto, filtrar activas y restauradas, abrir una sesión viva. Desvincular un proyecto descartable y comprobar el directorio. | Misma identidad/PID de sesión. Carpeta conservada. Confirmación de eliminación de metadatos aplicable. | NOT TESTED · capturas, IDs, PID y verificación de carpeta. |
| R6-M02 | Abrir Nueva sesión. Alternar Conversación y Terminal, escoger proyecto, agente y modelo disponible. Componer por IME, cancelar y volver a confirmar. | Wordmark centrado. Sin requests ni procesos al seleccionar. El envío explícito usa solo texto confirmado. | NOT TESTED · captura, registro de hijos y eventos redacted. |
| R6-M03 | Abrir los seis menús. Navegar por teclado y Escape; verificar retorno de foco, tooltips, Ctrl+C y clipboard en TUI. Abrir paleta y ejecutar una acción cada vez. | Acciones de contexto y nombres legibles por UIA. El PTY recibe los atajos pertinentes. | NOT TESTED · capturas, comprobación UIA y fixture VT. |
| R6-M04 | Abrir fixture de 3/100/10.000 líneas. Copiar Unicode, buscar, filtrar Changes, seleccionar ruta staged y unstaged, recorrer los tres hunks y alternar unificado/paralelo. Abrir contexto completo. | Columnas, gutters y contenido alineados, contador coherente, aviso parcial visible y selección/copia correctas. | NOT TESTED · capturas, Git de control y texto copiado. |
| R6-M05 | Mantener dos terminales vivas, mostrar terminal inferior, reajustar divisor, cambiar entre Files/Changes/Diff y los layouts disponibles. Cerrar y reabrir el workspace. | PIDs estables durante navegación. Ocultar conserva procesos. Restauración con cero hijos hasta lanzamiento explícito. | NOT TESTED · capturas y PID antes, durante y después. |
| R6-M06 | Buscar cada preferencia activa. Probar tamaño fuera de rango, guardar uno válido, cancelar otro, abrir una terminal nueva y restablecer. Reabrir Settings. | Validación visible y almacenamiento coherente, con etiqueta de efecto real. | NOT TESTED · capturas y diferencias de TOML revisadas sin secretos. |
| R6-M07 | Crear y editar notas por cada ámbito. Reabrir Memory y provocar conflicto mediante el fixture CAS. Revisar Context Inspector sin métricas. | Texto y ámbitos conservados. Conflicto recuperable y N/A para datos ausentes. | NOT TESTED · capturas y resultado del fixture. |
| R6-M08 | En la sesión externa autorizada, recibir streaming, expandir una herramienta real cuando exista, cancelar y volver a escribir. Comprobar foco mientras PowerShell permanece independiente. | Estado verificable, compositor accesible y cancelación sin pérdida de entrada. | BLOCKED · requiere autorización y hito real OpenCode según ADR 0005. |
| R6-M09 | Al tener sesiones vivas, cerrar mediante barra, Alt+F4 y menú de sistema, primero cancelar y luego confirmar. Probar minimizar, restaurar, arrastrar, Snap y resize. | Cancelar conserva PIDs. Confirmar elimina hijos supervisados. | NOT TESTED · capturas y PIDs. |
| R6-M10 | Comparar candidato y baseline en mismo hardware, perfil, DPI, fixture y carga. Repetir arranque, idle y dos sesiones; ampliar a más sesiones si viable. | Reportar medición, herramienta, muestra y límites. Separar memoria/CPU de app e hijos y backend de tiempo de presentación. | NOT TESTED · logs, muestras crudas y comparación. |

## Resoluciones y escala

| Cliente físico objetivo | 100 % | 125 % | 150 % | 200 % |
|---|---|---|---|---|
| 1280×720 | NOT TESTED | NOT TESTED | NOT TESTED | NOT TESTED |
| 1440×900 | NOT TESTED | NOT TESTED | NOT TESTED | NOT TESTED |
| 1920×1080 | NOT TESTED | NOT TESTED | NOT TESTED | NOT TESTED |

Cada celda cubre Home, Hub, Review y Settings, layout estrecho, edición IME, foco visible, contraste, clipping y overflow. Registrar ancho/alto en px físicos, viewport lógico, estado normal/maximizado, pasos y resultado observado. Si una combinación no puede reproducirse, registrar **BLOCKED** con su causa. Las pruebas de geometría en Rust se registran aparte. Las escalas de Windows requieren el permiso aplicable para cambiar ajustes globales. [Baseline local](G3-LOCAL-VALIDATION.md)

## Registro por corrida

| Caso | Resultado observado | Estado final | Evidencia y detalle de errores |
|---|---|---|---|
| ID de la matriz | Anotar pasos completados, versión, DPI, tamaño, fixture y resultado. | PASS / FAIL / BLOCKED / NOT TESTED | Ruta local, hash cuando aplique y descripción del bloqueo. |

## Validación técnica de R6.7

```powershell
cargo fmt --all -- --check
cargo check --workspace --all-targets --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo audit
cargo deny --locked check
cargo build --workspace --release --locked --target x86_64-pc-windows-msvc
```

Guardar comandos, códigos, salida original, identidad del artefacto y toolchain. Repetir optativas de VT/Unicode, PowerShell 7 y 20 sesiones con los fixtures existentes y su intérprete explícito. Para comparar rendimiento, usar el protocolo local original con mismas condiciones y registrar por separado memoria privada, working set, CPU, tiempo de arranque y métricas de presentación disponibles. [Verificación anterior](G3-TARGETED-STABILIZATION.md#verificación-del-candidato) · [Métricas históricas](G3-LOCAL-VALIDATION.md)

## Evidencia de seguimiento R6

**Candidato `87BD884BF5A5BCCBA1EA35EF1A7FD0981609214A1A1ED9751D3D295B6E24A4EF`.** PASS en las categorías significa que su vista y su estado se observaron en el binario real. La matriz de preferencias describe el alcance de su backend. La aprobación del propietario sigue pendiente. [Contratos de Settings](G3-UX-R6-SETTINGS-MATRIX.md)

| ID | Superficie | Estado | Observación y evidencia |
|---|---|---|---|
| R6-V01 | Nueva sesión · Conversation | PASS | Wordmark, placeholder, estado local de OpenCode y acceso a configuración visibles. Modelo y modo se anuncian como disponibles después de conectar cuando el runtime los reporte. [Captura](evidence/g3-ux-r6/followup/01-conversation.jpg) |
| R6-V02 | Nueva sesión · Terminal | PASS | Selector de PowerShell y perfil visibles. Cambiar de modo no lanzó el shell. [Captura](evidence/g3-ux-r6/followup/02-terminal.jpg) |
| R6-V03 | Workspace Hub | PASS | Proyecto de prueba y PowerShell restaurado sin proceso activo. [Captura](evidence/g3-ux-r6/followup/03-hub.jpg) |
| R6-V04 | Sidebar expandida | PASS | Se abrió con Ctrl+Shift+E desde Review. [Captura](evidence/g3-ux-r6/followup/21-sidebar.jpg) |
| R6-V05 | Settings Center | PASS | Vista dedicada con las 14 categorías. [Captura](evidence/g3-ux-r6/followup/04-settings.jpg) |
| R6-V06 | Appearance | PASS | Categoría disponible. Ancho y visibilidad lateral usan el backend local. [Captura](evidence/g3-ux-r6/followup/05-appearance.jpg) |
| R6-V07 | Terminal | PASS | Categoría disponible. Fuente, tamaño y scrollback aplican a sesiones nuevas. [Captura](evidence/g3-ux-r6/followup/06-settings-terminal.jpg) |
| R6-V08 | Agents | PASS | Categoría parcial. Existe detección local de ejecutables. Autenticación y capacidades requieren prueba por proveedor. [Captura](evidence/g3-ux-r6/followup/07-agents.jpg) |
| R6-V09 | Providers & Models | PASS | Categoría pendiente. OpenCode administra su autenticación. El catálogo y la selección dependen de capacidades negociadas. [Captura](evidence/g3-ux-r6/followup/08-providers-models.jpg) |
| R6-V10 | MCP Servers | PASS | Categoría pendiente. Requiere una integración autorizada. [Captura](evidence/g3-ux-r6/followup/09-mcp.jpg) |
| R6-V11 | Skills | PASS | Categoría pendiente. Interoperabilidad skills.sh en G4-I10 bajo ADR 0008. [Captura](evidence/g3-ux-r6/followup/10-skills.jpg) |
| R6-V12 | Memory | PASS | Categoría disponible. Gestiona Memory explícita local con ámbitos Personal, Project y Module. En esta corrida solo se abrió la categoría. [Captura](evidence/g3-ux-r6/followup/11-memory.jpg) |
| R6-V13 | Keybindings | PASS | Categoría parcial. Expone atajos actuales. Personalización y detección de conflictos pendientes. [Captura](evidence/g3-ux-r6/followup/12-keybindings.jpg) |
| R6-V14 | Privacy & Security | PASS | Categoría informativa parcial. Sin cambios en las protecciones ni en las preferencias de seguridad. [Captura](evidence/g3-ux-r6/followup/13-privacy.jpg) |
| R6-V15 | Menú principal | PASS | Seis grupos visibles y submenú File abierto. [Captura](evidence/g3-ux-r6/followup/15-main-menu.jpg) |
| R6-V16 | Menú contextual de sesión | PASS | Menú de PowerShell restaurado visible. Rename y Close session no se ejecutaron. [Captura](evidence/g3-ux-r6/followup/14-context-menu.jpg) |
| R6-V17 | Review con lista de archivos y unificado | PASS | Staged y unstaged separados, mismo archivo, rama y aviso de cobertura parcial visibles. [Captura](evidence/g3-ux-r6/followup/16-unified-1-of-3.jpg) |
| R6-V18 | Navegación de Review | PASS | Avance de 1 a 2 y 3 comprobado por clic. Tooltip Next hunk visible. El contador sigue la selección, sin seguir el scroll manual. [Captura](evidence/g3-ux-r6/followup/17-unified-2-of-3.jpg) |
| R6-V19 | Diff paralelo | PASS | Dos columnas con gutters, cambios y lista visibles. [Captura](evidence/g3-ux-r6/followup/19-side-by-side.jpg) |
| R6-V20 | Acciones secundarias de Review | PASS | More actions abrió el menú con copia, navegación de archivos y opciones de contexto. [Captura](evidence/g3-ux-r6/followup/20-review-actions.jpg) |
| R6-V21 | Workspace paralelo | PASS | Dos PowerShell y dos conhost distintos. Al ir a Review y volver se conservaron los cuatro PID. [Captura](evidence/g3-ux-r6/followup/22-parallel-terminals.jpg) |
| R6-V22 | Nombre accesible de los iconos en UIA | FAIL | El árbol de Windows expone la decoración Win32 y no identifica los botones GPUI. Los tooltips observados funcionan. |
| R6-V23 | IME, otros DPI y todos los atajos | NOT TESTED | Solo se verificó el atajo de sidebar en el candidato actualizado. La aceptación física completa queda pendiente. |
| R6-V24 | OpenCode ACP autenticado, streaming y cancelación | BLOCKED | Evidencia real y autorización de proveedor pendientes conforme a ADR 0005 y SEC-G1-001. |

La [captura del tercer hunk](evidence/g3-ux-r6/followup/18-unified-3-of-3.jpg) completa la secuencia 1–2–3. El [manifiesto local](../../target/g3-ux-r6-followup/capture-manifest.csv) identifica 22 JPEG de 1442×882 con hashes distintos. La muestra de [PID anterior](../../target/g3-ux-r6-followup/parallel-pids-before.json) coincide con la [posterior](../../target/g3-ux-r6-followup/parallel-pids-after.json). El [árbol UI Automation](../../target/g3-ux-r6-followup/review-uia.txt) documenta la limitación.

## Product Experience

| ID | Acción en el perfil de prueba | Resultado sobre 3034D9BD…6E8577E |
|---|---|---|
| R6-P01 | Abrir Nueva sesión en ambos modos, Hub, sidebar y menú principal. Probar acceso directo a Settings. | PASS. Se verificaron ambas modalidades y las cuatro superficies. [Hub](evidence/g3-ux-r6/product/20-workspace-hub.jpg) · [Settings](evidence/g3-ux-r6/product/03-settings.jpg) |
| R6-P02 | Abrir las 14 categorías y verificar sus estados y búsqueda. | PASS para apertura de las 14 categorías y filtro `scrollback`. FAIL para cierre del diálogo tras Find. NOT TESTED para interacción exhaustiva con sus controles. [Filtro](evidence/g3-ux-r6/product/32-settings-search.jpg) |
| R6-P03 | Guardar y restablecer preferencias de Terminal. Comprobar persistencia y conservación de preferencias independientes. | PASS para modificar y restablecer tamaño y ancho en la UI. PASS automatizado para reapertura del repositorio TOML y conservación del ancho durante el reset de Terminal. NOT TESTED para cambio de fuente o scrollback y reapertura de la app por vía física. [Reset](evidence/g3-ux-r6/product/08-terminal-reset.jpg) |
| R6-P04 | Avanzar por los cambios de medium.rs. Alternar modos y redimensionar Review. | PASS para 1–2–3 por clic, desplazamiento que mostró las líneas 50 y 90 y conservación del tercer cambio en paralelo. NOT TESTED para resize del divisor. [Paralelo](evidence/g3-ux-r6/product/17-review-side-by-side.jpg) |
| R6-P05 | Verificar menú flotante, Escape, advertencia de cobertura y copia. | PASS para menú flotante, cierre por clic en More actions y advertencia visible. FAIL para cierre con Escape. NOT TESTED para clipboard. [Menú](evidence/g3-ux-r6/product/18-review-popover.jpg) |
| R6-P06 | Crear, buscar, editar y reabrir una nota. Verificar revisiones y ámbitos. | PASS para creación y edición Unicode hasta revisión 2 y aislamiento Personal/Project. NOT TESTED para búsqueda, reapertura, Module y borrado. [Revisión 2](evidence/g3-ux-r6/product/11-memory-revision-2.jpg) |
| R6-P07 | Abrir dos PowerShell desde la UI, navegar al Hub y volver. Verificar restauración, cancelar el cierre y después confirmarlo. | PASS. Dos PowerShell y dos conhost mantuvieron sus PID en la navegación. Restauración inicial sin hijos. Cancel conservó la ventana y sus dos sesiones activas. Confirmar el cierre terminó los cinco PID verificados. [Captura](evidence/g3-ux-r6/product/19-parallel-terminals.jpg) · [PID](../../target/g3-product-experience/parallel-pids-after.json) · [Cierre](../../target/g3-product-experience/parallel-pids-after-close.json) |
| R6-P08 | Comprobar atajos, Tab, UIA, IME y DPI. | NOT TESTED, excepto Escape en R6-P05. El FAIL UIA registrado para el candidato anterior permanece como antecedente. |
| R6-P09 | Validar OpenCode real, streaming, cancelación y estados de reconexión con la autorización correspondiente. | BLOCKED · ADR 0005 y SEC-G1-001 |

El [informe Product Experience](G3-UX-R6-PRODUCT-EXPERIENCE.md) reúne la comparación, la identidad exacta y las limitaciones. La escala de Windows no se midió en esta ronda.
