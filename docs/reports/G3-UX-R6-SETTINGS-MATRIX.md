# G3-UX-R6.0 — Matriz de preferencias

Los identificadores con ruta TOML corresponden al esquema v1 real. Las demás filas indican superficies verificadas o propuestas. **Disponible** significa que existe una operación accesible. **Parcial** identifica implementación incompleta o una diferencia entre esquema y efecto. **Pendiente** deja la fila fuera de los controles activos de R6.4.

## Contratos existentes

| Categoría e ID | Tipo y valor inicial | Validación y descripción | Ámbito y persistencia | Aplicación y restablecimiento |
|---|---|---|---|---|
| General · `general.restore_layout` | bool · true | Decide si se carga el layout al abrir. El layout conserva referencias y nunca inicia procesos. | Global · TOML | Parcial. Se lee al abrir la app. Proponer switch con reset a true y etiqueta «Al volver a abrir». |
| General · `general.confirm_close` | bool · true | Campo del esquema. El cierre con procesos usa el flujo de confirmación vigente. | Global · TOML | Parcial. Efecto del valor false sin verificar. Conservar la confirmación obligatoria de procesos. |
| Appearance · `appearance.sidebar_width` | entero · 248 px lógicos | Rango 200–340. Ancho de la sidebar. | Global · TOML | Disponible. Ajuste existente. Proponer reset a 248. |
| Appearance · `appearance.sidebar_visible` | bool · false | Visibilidad global de base. R5 mantiene preferencias en memoria según la vista. | Global · TOML y estado por vista | Disponible. Reset propuesto a false para la preferencia global. |
| Appearance · `appearance.ui_font` | enum · Inter | Inter es la única variante persistible. | Global · TOML | Parcial. Presentar como valor informativo hasta que exista una segunda familia aprobada. |
| Terminal · `terminal.font` | enum · Azeret Mono | JetBrains Mono admitida si está disponible. | Global · TOML | Disponible. Aplica a sesiones nuevas. Reset propuesto a Azeret Mono. |
| Terminal · `terminal.font_size` | entero · 14 px lógicos | Rango inclusivo 8–32 en formulario y almacenamiento. | Global · TOML | Disponible. Aplica a sesiones nuevas. Reset propuesto a 14. |
| Terminal · `terminal.scrollback_lines` | entero · 10.000 | Rango inclusivo 0–200.000. | Global · TOML | Disponible. Aplica a sesiones nuevas. Reset propuesto a 10.000. |
| Notifications · `privacy.desktop_notifications` | bool · false | Cambia al confirmar persistencia. Payload mínimo. | Global · TOML | Disponible. Reset propuesto al valor false. Entrega física y filtros por evento requieren evidencia propia. |
| Privacy · `privacy.diagnostics_opt_in` | bool · false | Campo del esquema. Flujo de diagnóstico conectado pendiente de demostrar. | Global · TOML | Parcial. Omitir control hasta que se defina y pruebe su efecto. |

El worker conserva la escritura atómica, rechaza claves desconocidas y valida antes de guardar. La propuesta de reset usa el setter validado de cada preferencia, con errores junto al control y sin tocar otras claves. Siempre indicar si el efecto es inmediato, requiere sesión nueva o requiere reabrir la aplicación. [Esquema y repositorio](../../crates/ryftcode-storage/src/settings.rs) · [Aplicación de preferencias](../../crates/ryftcode-app/src/native/workspace/preferences.rs)

## Superficies sin preferencia completa en el esquema

| Categoría | Disponible hoy | Pendiente o condicionado |
|---|---|---|
| General | Restauración inicial y confirmación efectiva de cierre supervisado. | Idioma ES/EN, proyecto predeterminado, inicio configurable y preferencias de sesión. Updater sujeto a su fase. |
| Appearance | Paleta oscura, Inter y cambio de ancho/visibilidad lateral. | Claro/sistema/temas, acento, densidad, zoom y fuente UI editable. Conservar paleta ANSI separada. |
| Terminal | Perfiles locales, elección de shell al lanzar, fuente/tamaño/scrollback. | Shell predeterminado configurable, cursor, parpadeo, ANSI, variables no sensibles y políticas de clipboard. |
| Workspace | Metadatos, árbol persistido y paneles reales. | Layout predeterminado, posición de sidebar/dock y presets como preferencias persistidas, con pruebas de identidad y foco. |
| Agents | Ejecutable y modalidad detectados, perfiles y OpenCode ACP condicionado. | Inventario de capacidades por versión, autenticación verificada, agente preferido y permisos según contrato negociado. |
| Providers & Models | Detección local y datos estructurados cuando el runtime los ofrece. | Catálogo, favoritos, visibilidad, modelo predeterminado, razonamiento y conexión oficial. Sin defaults antes de conocer capacidades. |
| MCP Servers | Sin gestor activo verificado. | Inventario, edición, habilitación y diagnóstico según fase y autorización, sin arranque al abrir ajustes. |
| Skills | ADR 0008 y directorio público de referencia. | Gestión nativa e interoperabilidad en G4-I10. No hay instalación ni carga automática en G3. |
| Memory | Personal, Project y Module, CRUD, búsqueda por ámbito y CAS. SQLite v3. | Destino dedicado. Uso como contexto de agentes exige alcance y consentimiento explícito. |
| Git & Review | Estado por documento. Selector de modo, contexto y colapso verificables. | Preferencias globales, wrap con virtualización, números de línea configurables y filtros por estado. |
| Keybindings | Registro, atajos vigentes y paleta. | Búsqueda dedicada, personalización, conflictos por contexto y reset. |
| Notifications | Toggle de escritorio. | Preferencias de errores, permisos y finalización por separado, sonidos y prueba de entrega OS. |
| Privacy & Security | Confirmaciones, políticas obligatorias y datos locales mínimos. | Exportación redactada, diagnósticos explícitos y administración de credenciales cuando exista backend aprobado. |
| Advanced & About | Información básica y atajos en shell. | Pantalla de versión/licencias, ruta de configuración, importación/exportación validada y restablecimiento granular. |

En R6.4 se mostrarán Terminal, Appearance, Notifications y los destinos informativos o funcionales disponibles. El buscador solo indexará filas visibles, incluidos sus sinónimos. La matriz se amplía con identificador estable, tipo, default, rango, ámbito, recuperación y prueba antes de activar cada fila nueva. [Especificación](../RYFTCODE-UI-UX-MASTER-SPEC.md)

## Product Experience · Preferencias conectadas

| Identificador | Control y restablecimiento | Efecto y verificación |
|---|---|---|
| `appearance.sidebar_visible` | Alternancia global desde Appearance. Predeterminado false. | Escritura por la ruta de preferencias existente. En Home, Hub y Review se conserva la visibilidad independiente por contexto. |
| `appearance.sidebar_width` | Pasos de 16 px lógicos y Reset a 248. Rango 200–340. | Reutiliza el guardado del ancho. El cambio se observa al volver al workspace. |
| `terminal.font` | Alterna Azeret Mono y JetBrains Mono si esta última está instalada. | Aplica a sesiones nuevas. Reset de grupo a Azeret Mono. |
| `terminal.font_size` | Pasos de 1, de 8 a 32. El formulario admite valor exacto. | Aplica al crear una sesión. Reset de grupo a 14. |
| `terminal.scrollback_lines` | Pasos de 1.000 dentro de 0–200.000. Se mantiene la entrada exacta. | Aplica al crear una sesión. Reset de grupo a 10.000. |
| `privacy.desktop_notifications` | Interruptor con estado real, valor inicial false. | Reutiliza la confirmación asíncrona del worker. |
| Memory | Página dedicada, filtros por ámbito y operaciones existentes. | SQLite con confirmación y CAS. |
| Keybindings y Agents | Listado de atajos registrados e inventario local de ejecutables. | Sin personalización ni estado de autenticación inferido. |

La prueba nueva abre el repositorio TOML una segunda vez, restablece Terminal y comprueba que el ancho de sidebar se conserva. Los campos de las demás categorías mantienen las dependencias listadas arriba.
