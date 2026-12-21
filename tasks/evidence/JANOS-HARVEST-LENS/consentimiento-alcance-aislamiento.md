# Harvest Lens — consentimiento, alcance y aislamiento

Ficha 6BA7B71D29B2. Dictamen documental del plano A, corte 2026-12-21 UTC. D = declaración documentada, I = inferencia expresamente identificada, U = desconocido. Fuente local congelada de los siete expedientes: commit `9eb9ac41d8907267b3b04331a4196c3e581204d3` de Delfos, directorio `tasks/evidence/ATENEA-COORDINACION-ESTADO-DEL-ARTE-01/`. La matriz de Janos es el inventario común. Cada pin identifica el repositorio donante consignado en su expediente. Una página de documentación sin versión fijada tiene únicamente la fecha de consulta como corte.

| Donante (expediente, pin, fecha UTC, sección) | Consentimiento declarado | Alcance declarado | Separación entre descripción y garantía |
|---|---|---|---|
| Codex — codex.md — `a427ba2e55fe4f5e968a9e7a9f7ba48a0d952ca1` — 2026-12-21 — Fuentes, Mecanismos, Limitaciones (Approvals and sandbox controls, documentación consultada sin pin propio) | D: herencia de controles de aprobación del contexto padre. | D: controles de sandbox heredados. | I: la herencia describe continuidad de reglas. U: garantía efectiva e independiente de aislamiento. |
| OpenCode — opencode.md — `b337d116106791f40873872788b24befca4e1736` — 2026-12-21 — Fuentes, Mecanismos, Limitaciones (Agents, permissions) | D: configuración allow/ask/deny. | D: alcance declarativo de permisos por agente. | I: política declarada permite distinguir solicitudes y decisiones configuradas. U: aplicación efectiva de la política y aislamiento. |
| MCP Agent Mail Rust — mcp-agent-mail.md — `7152bcfcbfc91c35888c5947aab5d6bcafd57abf` — 2026-12-21 — Fuentes, Mecanismos, Limitaciones (reservas de archivos) | U: no se acredita consentimiento del usuario para acceso por el hecho de reservar un archivo. | D: reservas de archivos de carácter consultivo. | I: la coordinación declarada puede reducir colisiones. U: permisos efectivos del sistema operativo y garantía de aislamiento. |
| Symphony — symphony.md — `be10a1b79df723d6d7612b5651c8522704dafb2e` — 2026-12-21 — Fuentes, Mecanismos, Limitaciones (SPEC §§7–8) | U: consentimiento del usuario final. | D: espacio de trabajo por incidencia. | I: esa unidad define una separación declarativa del trabajo. U: aislamiento efectivo de ejecución. |
| ACP — acp.md — `0514d64fa228df0b9def0446829d49046fc2e0f4` — 2026-12-21 — Fuentes, Mecanismos, Limitaciones (Prompt turn, permission request) | D: solicitud de permiso sujeta a política del cliente. | D: contexto de la solicitud en el turno del protocolo. | I: el intercambio expresa una decisión de permiso. U: alcance efectivo en el sistema de archivos y garantía de aislamiento. |
| A2A — a2a.md — `bdd9c9edfaeb11c33714fee059bd73c65ddda4d9` — 2026-12-21 — Fuentes, Mecanismos, Limitaciones (Agent Card §13) | U: consentimiento efectivo de la persona usuaria. | D: alcance y autenticación declarados en Agent Card. | I: la descripción puede orientar la evaluación previa del alcance. U: aplicación efectiva de autenticación, consentimiento y aislamiento. |
| Temporal — temporal.md — `498fe258b86612f1001b8aebc0567997ab634265` — 2026-12-21 — Fuentes, Mecanismos, Limitaciones (Idempotency) | U: consentimiento del usuario. | D: contrato de efectos condicionado a idempotencia; U: alcance de acceso autorizado. | I: la descripción permite separar reintentos de autorización, que requiere evidencia propia. U: garantía de aislamiento. |

## Dimensiones del plano A

| Donante | COS | MAD | LIC-INF-TOS | DOM | EVI |
|---|---|---|---|---|---|
| Codex | U | U | D Apache-2.0; U condiciones INF/TOS | U | D expediente y referencia; U efectividad |
| OpenCode | U | U | D MIT; U condiciones INF/TOS | U | D expediente y referencia; U efectividad |
| MCP Agent Mail Rust | U | U | D MIT con Rider OpenAI/Anthropic según expediente; U condiciones INF/TOS | U | D expediente y referencia; U efectividad |
| Symphony | U | U | D Apache-2.0; U condiciones INF/TOS | U | D expediente y referencia; U efectividad |
| ACP | U | U | D Apache-2.0; U condiciones INF/TOS | U | D expediente y referencia; U efectividad |
| A2A | U | U | D Apache-2.0; U condiciones INF/TOS | U | D expediente y referencia; U efectividad |
| Temporal | U | U | D MIT; U condiciones INF/TOS | U | D expediente y referencia; U efectividad |

Las declaraciones de licencia se atribuyen a las secciones Fuentes y Plano A de los mismos expedientes, pins y fechas de las siete filas anteriores. Este dictamen no infiere compatibilidad ni disponibilidad operativa de una licencia. No hay puntuaciones ni mediciones de coste, madurez, dominancia, latencia o ejecución para este mecanismo.

## Plano B

Pendiente de decisión y revisión. Sería admisible una comprobación estática con registros sintéticos que separe una declaración de autorización de una declaración de alcance y registre U cuando falte evidencia de aplicación. El control negativo debe rechazar una fila sin procedencia o una garantía declarada sin respaldo. Este plano no presupone asistentes, conexiones, ejecución, datos reales ni efectos externos.

## Resultado de preparación

Se reconciliaron siete expedientes de la matriz y sus tres aspectos declarativos; las afirmaciones se atribuyen a pin, fecha y sección, con las inferencias y desconocidos visibles. La preparación se limita a fuentes locales y carece de comprobaciones de ejecución o latencia. Pendientes revisión independiente y acreditación del criterio integral. La ficha y su centinela se conservan.
