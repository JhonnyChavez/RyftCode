# RyftCode — Manual de identidad v1.1

Estado: nombre elegido para desarrollo; disponibilidad comercial, dominios y marcas pendientes. Sustituye el manual RyftCode v1.0. Mantener identificadores de marca desacoplados del núcleo.

## 1. Marca

- Nombre visible y en texto: RyftCode; producto: RyftCode Terminal.
- Identificador de desarrollo: `ryftcode`; repositorio: `ryftcode`.
- Descriptor: Native Agent Workspace.
- Eslogan: Parallel by nature.
- Eslogan secundario: One workspace. Multiple agents. Full control.
- Posicionamiento: terminal de escritorio nativa orientada a ejecutar y coordinar agentes de programación de distintos proveedores.
- Principios: native, fast, connected, secure, developer-first, modular.
- Voz: directa, técnica, concisa, sin promesas de rendimiento o seguridad no verificadas. Inglés inicial propuesto, localización en español.

## 2. Logotipo

Rayo geométrico angular naranja como isotipo conceptual, con wordmark RyftCode en Azeret Mono Bold: Ryft blanco y Code naranja en fondo oscuro. Versiones horizontal, vertical, isotipo y monocromática; icono sobre cuadrado negro/grafito de esquinas redondeadas. No usar gradientes ni brillos fuertes. Probar legibilidad a 16, 24, 32, 48, 128, 256, 512 y 1024 px. Preparar SVG, ICO, ICNS y PNG propios. Logo conceptual, aún sin activos definitivos.

## 3. Tokens de color (tema oscuro inicial)

| Token | HEX | Uso |
|---|---|---|
| app.background | #080808 | Fondo general |
| terminal.background | #080808 | Fondo de PTY |
| sidebar.background | #101010 | Panel lateral |
| surface.base | #141414 | Barra superior y superficies |
| surface.raised | #1C1C1C | Menús y selección |
| surface.hover | #222222 | Hover |
| border.subtle | #262626 | Separadores |
| border.strong | #3A3A3A | Límites activos |
| text.primary | #FAFAFA | Texto principal |
| text.secondary | #A3A3A3 | Texto secundario |
| text.muted | #858585 | Texto auxiliar |
| accent.primary | #FF5722 | Identidad, foco activo |
| accent.hover | #FF7043 | Interacción |
| accent.pressed | #E64A19 | Pulsación |
| accent.on | #080808 | Texto sobre naranja |
| status.running | #FF5722 | Ejecución |
| status.waiting | #F59E0B | Espera / aprobación |
| status.completed | #22C55E | Finalización correcta |
| status.failed | #EF4444 | Error |
| status.info | #38BDF8 | Información |
| status.idle | #858585 | Inactivo |

No depender solo del color: acompañar estados con icono y texto. No usar blanco sobre naranja brillante para texto pequeño; verificar contraste WCAG AA (4.5:1 texto normal, 3:1 texto grande y componentes relevantes). Separar la paleta de interfaz de las 16 ANSI y colores truecolor del emulador; no recolorear salidas de terceros. En diff propio, fondo verde #102A1A y rojo #351819, con signos +/− y texto de contraste suficiente. Todos los tokens centralizados y editables; evitar valores sueltos en componentes.

## 4. Tipografía y medidas

- Azeret Mono para marca (700), títulos técnicos (600), pestañas y barra de estado (500), terminal/diffs (400); Inter para sidebar, controles y settings (400/500/600). JetBrains Mono alternativa seleccionable para terminal; fallback sans, monospace y símbolos Unicode. Validar licencias de redistribución y conservar avisos.
- UI 13 px; auxiliar 12 px; títulos 15–16 px; terminal 14 px configurable, interlineado inicial 1.3 sujeto a métricas reales. Ligaduras terminal opcionales, apagadas inicialmente para preservar legibilidad y geometría de celdas. Unidades lógicas con escalado DPI.
- Escala de espacios: 4/8/12/16/24/32. Bordes de 1 px lógico, radios 4/6/8; separadores sin sombras pesadas.
- Sidebar por defecto 248 px, rango 200–340 y colapsable; barra superior 36–40 px, barra inferior 26–30 px, filas de sesión 44–52 px. Medidas propuestas, no extraídas literalmente de la referencia.
- Animaciones de 100–150 ms solo para transiciones útiles; respetar reducción de movimiento y no animar el terminal continuamente.

## 5. Dirección de interfaz

Referencia aportada por el usuario: captura de Midudev (HXlXtF5XoAAs98Z.webp). Observaciones: sidebar oscura con New session, buscador, filtros All/Waiting/Working, sesiones agrupadas por proyecto con icono de proveedor, estado y tiempo; pestañas horizontales, dos terminales lado a lado con diferencias de código ANSI, línea de entrada por panel y estado inferior; sección Archived abajo. Los controles de ventana de la referencia son macOS; respetar controles y convenciones del sistema anfitrión.

RyftCode toma el patrón de distribución, no copia marca ni código. Área de trabajo densa, sin tarjetas grandes ni fondos decorativos. Acento naranja reservado para foco, selección, ejecución y acciones principales; diffs y estados conservan sus colores funcionales. Los logotipos de proveedores deben diferenciarse de la marca RyftCode y respetar sus condiciones. Pestañas con texto truncado, tooltips y sin salto de línea; paneles redimensionables con mínimo útil; posibilidad de ocultar sidebar.

## 6. Lenguaje de estados y componentes

- Idle: gris, círculo vacío; Starting/Running: naranja, actividad; Waiting for input/approval: ámbar, reloj o escudo; Completed: verde, check; Failed: rojo, error; Cancelled: gris, stop; Disconnected: gris, enlace interrumpido.
- No presentar estados, métricas, modelos o tiempos que el adaptador no pueda determinar; mostrar Unknown o N/A.
- Botón principal naranja con texto oscuro, secundarios grafito con borde, iconos lineales de 16/18 px, foco visible por teclado. Estados destructivos en rojo, no naranja. Etiquetas explícitas para aprobaciones; sin aprobación automática implícita.
- Vistas vacías: texto breve y acción concreta; errores: causa y recuperación; sesiones archivadas fuera de la lista activa.
- Idioma inicial en inglés; preparar claves de traducción, sin cadenas incrustadas. Atajos y accesibilidad de acuerdo con sistema operativo.

## 7. Ecosistema y entregables futuros

RyftCode Terminal, RyftCode Core, RyftCode Agents, RyftCode Orchestrator, RyftCode CLI, RyftCode Remote, RyftCode SDK. No son productos existentes ni compromisos de alcance de MVP.

Activos planificados: `assets/brand/logo.svg`, `logo-horizontal.svg`, `mark.svg`, `icon.ico`, `icon.icns`, `icon.png`, `assets/themes/ryftcode-dark.toml`, tokens tipográficos y espaciado, documentación. No se incluyen binarios o SVG finales en esta versión.

## 8. Siguientes etapas

1. Identidad (este documento, pendiente de validación de marca y logo).
2. Brief UI/UX: definido en RYFTCODE-UI-UX-v1.0.md.
3. Prompt técnico maestro y roadmap por tareas: validar GPUI en Windows, prototipo PTY y terminal, multiplexación, agentes, persistencia, seguridad, pruebas y empaquetado.

No afirmar rendimiento, compatibilidad o seguridad como resultados medidos antes de ejecutar pruebas. La paleta y medidas son decisiones creativas propuestas, no una reproducción exacta de la captura.
