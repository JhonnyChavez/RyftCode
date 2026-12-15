# ADR 0007 · Inteligencia propia e independencia tecnológica

**15 de diciembre de 2026 · Aceptado para el desarrollo condicionado de G3.** Complementa [ADR 0004](0004-native-agent-workspace.md), [ADR 0005](0005-g3-conditioned-transition.md) y [ADR 0006](0006-g3-ui-workstream.md). El propietario mantiene G4 sin autorización.

## Contexto

RyftCode tiene terminales reales, workspace nativo y adaptadores externos en desarrollo. La investigación pública de Command Code aporta referencias funcionales de herramientas, memoria y harness, pero el propietario no desea integrar ese producto directamente. Se requiere independencia comercial y técnica sin perder interoperabilidad existente.

## Decisión

1. Diseñar RyftCode Agent, Harness, Memory, Tools, Guard, Context, Teams y Evals como implementaciones originales en Rust. Ninguna dependencia, adaptador, API ni modelo propietario de Command Code. Utilizar estándares públicos y APIs autorizadas de modelos cuando sean necesarios.
2. Mantener OpenCode ACP y Codex App Server, CLI y contratos G3. El control de las herramientas propias no se extiende a herramientas internas externas. Diferenciar aislamiento de cambios y sandbox de seguridad.
3. Adoptar `docs/RYFTCODE-INTELLIGENCE-MASTER-SPEC.md` como complemento de UI/UX Master Spec. En G3 preparar contratos y memoria explícita local de alcance acotado, sin inferencia ni ejecución autónoma; G4 incorpora runtime propio tras gate y autorización. No convertir estas tareas nuevas en bloqueos retroactivos de G3.
4. Mantener R5, OpenCode antes de Codex, gates y SEC-G1-001. Conservar Windows-first, Rust/GPUI y storage/supervisor existentes. No ampliar autorizaciones de compilación, ejecución, transferencia, publicación o pruebas externas.

## Alternativas descartadas

- Integrar directamente Command Code: reduce tiempo inicial pero introduce dependencia de runtime, permisos y servicios ajenos; contrario a decisión del propietario.
- Sustituir inmediatamente OpenCode/Codex por runtime propio: destruye inversión de G3 y amplía demasiado el riesgo. Mantener integración y runtime independiente.
- Entrenar LLM fundacional o clasificador propio desde ahora: no hay corpus validado, presupuesto ni evaluación suficiente; iniciar con reglas deterministas y propuestas revisables.

## Consecuencias

Mayor esfuerzo propio de ingeniería, seguridad, evaluación y soporte. Beneficio: control de contratos, memoria y herramientas propias; no garantía de calidad ni ausencia de reclamaciones. Registrar procedencia, licencias, decisiones y corpus sintéticos. Revisión jurídica y de seguridad antes de distribución. El agente propio sólo se habilita cuando existan capacidades y aislamiento verificados. G6 queda propuesto. ADR de implementación concretos podrán refinar límites y contratos sin debilitar políticas.
