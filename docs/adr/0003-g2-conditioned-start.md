# ADR-0003 — Inicio condicionado de G2 y límites de persistencia

- **Estado**: autorización administrativa vigente. G2-01 implementado de forma estática, pendiente de validación.
- **Fecha**: 2026-12-10.
- **Tareas**: G2-01 a G2-10, según el orden del roadmap.

El propietario autorizó iniciar G2 Agent Manager v0.2 mediante un **GO CONDICIONADO administrativo de G1**. G1 conserva su resultado técnico **PENDING** y sus evidencias. G1-MA-08 tiene PASS físico. G1-MA-09 registra FAIL en G1-UI y PASS funcional en la repetición de diagnóstico. La causa raíz del FAIL original sigue abierta. [Informe G1](../reports/G1-FINAL-REPORT.md).

SEC-G1-001 sigue **OPEN**. La autorización posterior de G2-01 permite cambios y revisión estática en el entorno actual. La compilación y ejecución de pruebas y candidatos se rigen por los controles de SEC-G1-001. Los binarios detectados permanecen en cuarentena y G3 sigue sin autorización. [Criterios de seguridad](../reports/SEC-G1-001-INCIDENT-REPORT.md#construcción-confiable-y-criterio-de-desbloqueo).

## Decisión técnica para G2-01

`ryftcode-storage` tendrá acceso exclusivo a SQLite y a la configuración TOML. La composición de la aplicación envía comandos a un worker de almacenamiento con capacidad acotada y recibe resultados tipados. El hilo GPUI conserva sus responsabilidades de UI. `ryftcode-agents` tendrá el catálogo, descubrimiento y perfiles cuando los casos de uso los necesiten. La aplicación traduce una selección de agente a `Launch` y conserva el `SessionManager` de G1 como propietario de las sesiones ConPTY.

Los ID `u64` de `ryftcode-core` siguen identificando objetos de ejecución y vistas. G2-01 diseña ID persistentes UUID según arquitectura. G2-03 resolverá el mapeo explícito al restaurar. El estado guardado representa metadatos y una observación histórica. Recuperar una vista no crea procesos. [Contrato SQLite y TOML](../g2-storage.md).

G2-01 se aprueba con evidencia de migración, rollback, reapertura, instancia de escritura única y recuperación de errores. G2-02 y G2-03 se apoyan en ese contrato. Se fijó `rusqlite` con `bundled` y `backup`, con checksums contrastados contra el registro. Quedan pendientes la resolución con Cargo y la auditoría en un entorno autorizado. [Informe de almacenamiento](../reports/G2-01-STORAGE-REPORT.md).
