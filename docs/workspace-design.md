# Diseño del workspace nativo

## Home y navegación

El arranque ordinario presenta Home con la marca RYFTCODE, un campo de nombre y selectores de tipo, proveedor, perfil y proyecto. El menú **+** agrupa **New terminal**, **Parallel workspace**, **Custom CLI** y los destinos compatibles. Las herramientas detectadas se abren por PTY mediante lanzamiento explícito. El compositor de conversación llegará con su runtime estructurado.

La navegación comienza colapsada si falta la preferencia. La barra superior permite mostrarla y abrir Workspaces. La Activity Bar de 44 px lógicos da acceso a Home, Projects, Terminal sessions, Session archive y Settings. La sidebar comienza en 248 px y se redimensiona entre 200 y 340 px. El chrome nativo sigue gestionando la ventana. [Refinamiento R2](reports/G2-UI-R2-REFINEMENT.md).

**Projects** abre el selector nativo de carpetas. El repositorio valida la ruta y usa identidad de directorio Windows para reconocer alias. Se puede buscar por nombre o ruta, seleccionar un proyecto activo, renombrar, archivar, restaurar y quitar su registro. Al quitarlo se pide confirmación y se conservan la carpeta y los procesos. **Terminal sessions** agrupa por proyecto o sesión independiente. **Find** filtra títulos y **Active** usa el estado real de proceso.

**Ctrl+Shift+P** abre la Command Palette. Se puede filtrar, moverse con flechas, ejecutar con Enter y cancelar con Escape. **Sidebar settings** edita el ancho. El ancho y la visibilidad se guardan al cerrar normalmente. La aplicación conserva TOML inválido y comunica errores de lectura o escritura.

**Terminal settings** guarda fuente, tamaño de 8 a 32 px lógicos y scrollback de 0 a 200000 líneas. La confirmación de escritura habilita los valores para sesiones nuevas. JetBrains Mono requiere una instalación existente. Azeret Mono sigue siendo la fuente incluida. **Toggle desktop notifications** guarda la preferencia. Los avisos de escritorio se solicitan cuando termina un proceso con RyftCode en segundo plano y excluyen el título y la salida de la sesión. Windows decide si los muestra. [Área de notificación de Windows](https://learn.microsoft.com/en-us/windows/win32/shell/notification-area).

**Session archive** lista, busca y elimina metadatos de sesiones terminadas. El menú de la sesión ofrece **Archive session** una vez que su proceso ha terminado y se ha cerrado la vista. **Restore view** crea una vista detenida con un identificador nuevo y deja disponible el registro original. Los perfiles de launcher conservan una etiqueta y el proveedor que la resuelve. Si la CLI ya no está disponible, el perfil queda inactivo. Los avisos de proceso se muestran dentro del workspace cuando se observa una transición a un estado final.

## Modelo y persistencia

| Elemento | Identidad y ciclo de vida |
|---|---|
| Proyecto | UUID de SQLite e identidad de directorio para deduplicación |
| Workspace | UUID estable para el workspace local de G2 |
| Pestaña y panel | Identidad en el snapshot v1 e ID remapeado a core al restaurar |
| Sesión | UUID de metadatos e ID de ejecución local. Asociación opcional a un proyecto |
| Terminal y proceso | ID local y proceso ConPTY administrado por Job Object. PID sólo en ejecución |
| Conversación y documento | Contratos reservados para G3, independientes de los ID de terminal |

El cierre confirmado guarda una revisión con metadatos de sesiones, árbol, proporciones, selección y preferencia de sidebar. El arranque verifica el DTO v1 y reconstruye el árbol mediante los límites de core. Una sesión recuperada es una vista detenida y seleccionable, sin relanzamiento ni scrollback. Con la restauración desactivada, el arranque presenta Home y conserva el snapshot previo. Un error de recuperación deja accesibles las terminales nuevas y conserva la revisión anterior. La persistencia en esta entrega se realiza durante el cierre normal.

**Terminal** conserva pestañas, splits y control de PTY. **Parallel terminals** crea dos PowerShell independientes en una pestaña nueva cuando hay capacidad. Volver a Home u ocultar la sidebar conserva las sesiones. Coding, Review, dock mixto, cambios de Git y conversaciones quedan reservados a G3. [ADR](adr/0004-native-agent-workspace.md).

El refinamiento G2-UI mantiene la arquitectura del workspace. Una vista detenida presenta el directorio y metadatos existentes. El inicio confirmado desde esa vista crea un PowerShell nuevo. El almacenamiento conserva la ruta registrada y deduplica por identidad canónica. El worker comprueba que una variante corta apunta al mismo destino antes de usarla como cwd. [Validación G2-UI](reports/G2-UI-REFINEMENT.md).


## Contrato propuesto de workspace mixto G3

La vista OpenCode incluye compositor inferior, mensajes virtualizados y Markdown nativo. El layout 2 guarda título, proveedor, proyecto y fecha de la conversación. La reapertura ofrece una conexión nueva explícita si el usuario la solicita. [Estado y límites](reports/G3-03-OPENCODE-ACP.md).

La implementación inicial ya conecta una vista de conversación OpenCode al árbol mixto. La referencia se guarda en el formato de layout 2. La reapertura muestra la vista desconectada. Cerrar la pestaña permite recuperar la conversación desde Home mientras su worker esté activo. [ADR de transición](adr/0005-g3-conditioned-transition.md) · [Estado de la integración](reports/G3-03-OPENCODE-ACP.md).

El árbol existente admitiría vistas heterogéneas: terminal, conversación, explorador, código, diff y cambios. Separar identidad y ciclo de vida de panel, pestaña, sesión de terminal, sesión de agente, conversación, proyecto y documento permite split horizontal o vertical, maximizar/restaurar, mover, cerrar y reordenar vistas sin destruir procesos ni conversaciones. Coding, Review, Terminal y Parallel serían presets de disposición; cambiarlos no inicia agentes ni termina sesiones.

La conversación nativa mostraría mensajes, streaming, Markdown y bloques de código, herramientas y permisos únicamente a partir de datos estructurados disponibles. El compositor ofrecería proveedor, modelo, modo, referencias y comandos según capacidades verificadas, con envío y cancelación explícitos; abrir un archivo no lo envía. Inter se reserva para conversación y Azeret Mono para código. No se muestran razonamientos privados o estados inventados.

La revisión nativa añade Files y Changes para el proyecto seleccionado, y comandos en la paleta. Abrir un archivo o un cambio añade un visor al árbol de paneles. Coding reúne Files y Changes y puede partir de una conversación existente; Review abre Changes y añade Diff al elegir un archivo. **Split review with active pane** permite añadir Files a una terminal o conversación abierta. Estas acciones conservan los procesos existentes.

Files carga carpetas bajo demanda y virtualiza las filas. Code usa Azeret Mono, con líneas numeradas y selección por línea. Diff comparte una lista virtualizada entre ambas columnas, puede ocultar contexto y ofrece navegación por hunks. El layout 3 guarda referencias de vistas, y cada vista restaurada queda disponible para una carga explícita. [Revisión nativa](reports/G3-NATIVE-CODE-REVIEW.md).

## Hub y compositor G3

El botón Workspace Hub abre proyectos y vistas recientes. La pestaña New session conserva el wordmark R3 y permite elegir Terminal o Conversation. El borrador conversacional vive en memoria por proyecto y se abre en el editor de la conversación después de la confirmación de conexión. Elegir el modo o escribir un borrador no ejecuta ni consulta un proveedor. El menú interior agrupa File, Edit, View, Go, Window y Help. La barra nativa de Windows conserva los controles de ventana y el menú usa el mismo flujo de cierre. [Especificación](RYFTCODE-UI-UX-MASTER-SPEC.md) · [Integración](reports/G3-UI-UX-INTEGRATION.md).

G3-UI-R5 separa el estado lateral de cada contexto. Terminal y Parallel leen y guardan la misma preferencia local anterior. Nueva sesión y Hub se abren inicialmente sin navegación lateral. Las vistas auxiliares pueden abrirla explícitamente durante el proceso. El Hub filtra la lista existente con un campo local. Su búsqueda no altera el filtro de terminales. El shell de prueba puede juntar las áreas Win32 y la barra GPUI de 40 px mediante una opción de lanzamiento. La decoración de Windows sigue siendo la predeterminada durante la aceptación. [Implementación y límites](reports/G3-UI-R5-NATIVE-SHELL.md).
