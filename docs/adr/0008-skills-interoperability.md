# ADR 0008 — Interoperabilidad de Skills y refinamientos Intelligence

**15 de diciembre de 2026 · Dirección de producto aceptada para consolidación documental de G3.** Complementa [ADR 0005](0005-g3-conditioned-transition.md), [ADR 0006](0006-g3-ui-workstream.md) y [ADR 0007](0007-independent-intelligence.md). La implementación de G4 requiere el gate y autorización.

## Decisión

Usar skills.sh como directorio público y Agent Skills como formato. RyftCode se limita a gestión nativa, importación revisada, interoperabilidad y carga contextual. Empezar con navegación externa e importación local o de fuente autorizada. Evaluar CLI oficial fijado solo con autorización. El paquete registra OIDC de Vercel y deja por verificar acceso directo desde escritorio. Node y los servicios en nube quedan fuera de los requisitos. Revisar origen, licencia y digest antes de habilitar una habilidad privada. Compartir con agentes exige consentimiento y los metadatos carecen de efecto sobre el sistema de permisos.

Command Code, BaseAI, Agr y Jev permanecen como referencias tecnológicas. Las dependencias, código, modelos y servicios de esos productos quedan fuera de la implementación.

Incorporar §15 de Intelligence Master Spec r1.1 dentro de G4-I02/03/04/06/07/08/09/10/11 y G5 existentes. Host en proceso hijo es candidato a ADR técnico, no decisión irreversible. Decision Engine no autoriza; Continuation Engine no supera presupuestos ni stop; File Intelligence no mezcla preferencias con código.

## Consecuencias

Menos duplicación de catálogo; dependencia de disponibilidad externa sólo para descubrimiento/descarga, habilidades aprobadas funcionan offline según requisitos. Verificar licencias, seguridad y compatibilidad por versión; soporte oficial RyftCode en CLI upstream no confirmado. G3 conserva prioridad R5, Memory, OpenCode real y luego Codex; SEC-G1-001 OPEN. Ninguna autorización nueva de ejecución, red, instalación, transferencia o publicación.
