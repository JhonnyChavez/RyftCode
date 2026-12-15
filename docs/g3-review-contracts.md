# Contratos de lectura para G3-05b y G3-07

Estos contratos preparan los límites del explorador, Git y Diff Viewer. La implementación queda sujeta a las dependencias del roadmap y el ADR 0005. [Roadmap](roadmap.md) · [ADR 0005](adr/0005-g3-conditioned-transition.md).

| Contrato | Entrada | Respuesta |
|---|---|---|
| Enumerar directorio | ID de proyecto, ruta relativa, cursor y límite | Página ordenada de nombres, tipo de entrada y cursor siguiente. Los enlaces se representan como entradas. |
| Leer documento | ID de proyecto, ruta relativa, revisión esperada y límite de bytes | Documento textual acotado o estado explícito de acceso denegado, cambiado, formato no admitido o demasiado grande. |
| Consultar cambios Git | ID de proyecto, raíz verificada y base explícita para comparar | Estado por ruta, pares de rutas para renombres y revisión de la consulta. |
| Leer diff | ID de consulta, ruta y límites de salida | Diff tipado por archivo con hunks, lados y números de línea, o estado explícito de truncado, binario o revisión obsoleta. |

La raíz autorizada pertenece al proyecto. La resolución debe validar el destino efectivo y evitar TOCTOU al abrir contenido, con pruebas Windows para junctions, enlaces, Unicode y rutas extendidas. Las lecturas y el análisis Git ocurren en workers cancelables, con colas acotadas. GPUI ignora respuestas de revisiones anteriores cuando el usuario cambia de proyecto o solicita otra vista.

Git recibe argumentos separados y un cwd verificado, con paginación y límites explícitos. El trabajo de lectura debe permanecer pasivo ante configuración no confiable y deshabilitar herramientas externas de diff, filtros de texto externos y paginadores cuando aplique. Worktrees y cualquier mutación tienen su propio comando autorizado. Las dos presentaciones del Diff Viewer comparten hunks tipados y no guardan contenido del archivo en el layout.

Los eventos estructurados del agente conservan identificadores por sesión, turno y herramienta. Un cambio de archivo sólo se vincula a un turno con evidencia estructurada. El diff de Git por sí solo informa cambios del repositorio. Los layouts persisten identidades y metadatos mínimos. Restaurarlos no inicia procesos ni accede automáticamente a documentos externos. [Modelo de persistencia](architecture.md).

## Contratos implementados

- `ReviewFiles` enumera un directorio por solicitud y acota la búsqueda por nombre. `read_text` valida la ruta relativa, el handle Windows y el límite de 1 MiB antes de entregar texto UTF-8. La enumeración aún usa rutas y requiere validación adicional ante sustituciones concurrentes de directorios.
- `GitRepository` acepta la raíz de un repositorio local con directorio `.git` real. Las consultas usan Git CLI con argv explícito, NUL para rutas, límites por comando y cancelación. El contrato devuelve cobertura parcial de unstaged. El diff reconoce el par anterior y posterior de un renombrado staged y consulta exclusivamente objetos locales. [Opciones de Git diff](https://git-scm.com/docs/git-diff) · [Objetos promisor y locks opcionales](https://git-scm.com/docs/git).
- El layout 3 guarda el proyecto, tipo de vista y ruta relativa cuando corresponde. Los formatos 1 y 2 conservan la lectura. Una revisión restaurada empieza sin datos y el usuario la carga explícitamente. Las tareas en vuelo se invalidan al cerrar una vista y la entrega de resultados comprueba la identidad de la solicitud.

La recarga de contexto completo solicita un diff nuevo y aplica el modo sólo al recibir un resultado válido bajo los límites existentes. El explorador puede abrir un directorio local validado en Windows Explorer con una acción explícita. El directorio se resuelve en el worker, se verifica con un handle y se pasa en un único argumento al ejecutable del directorio de Windows. El contrato excluye rutas UNC y formas que no se pueden entregar de manera inequívoca. [Integración y límites](reports/G3-UI-UX-INTEGRATION.md).
