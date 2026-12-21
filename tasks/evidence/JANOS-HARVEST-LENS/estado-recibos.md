# Harvest Lens — Estado, recibos y evidencia

Ficha JANOS-HARVEST-4056EA9B76FD. Dictamen documental para revisión independiente. Fuente de las siete fichas de evaluación Delfos: commit `9eb9ac41d8907267b3b04331a4196c3e581204d3`, directorio `tasks/evidence/ATENEA-COORDINACION-ESTADO-DEL-ARTE-01/`. Se conserva la evaluación previa; la matriz común queda como referencia de lectura.

D significa declaración documentada en aquella evaluación fijada, I una inferencia explícita sobre su pertinencia, U desconocido. Fecha de cada fila: fecha UTC del pin de fuente registrada en la evaluación. Una señal documental de estado no acredita el efecto realizado.

| Donante | Pin; fecha UTC; sección | Estado declarado | Recibo o ausencia | Trazabilidad y retención |
|---|---|---|---|---|
| Codex | a427ba2e55fe4f5e968a9e7a9f7ba48a0d952ca1; 2026-12-21 02:57:38; codex.md, Mecanismos | D: listado y seguimiento de hilos; distinción entre gestión de hilos y estado terminal | D: guía local contempla recibo nativo cuando exista; U: persistencia efectiva del recibo | D: identidad del hilo; U: alcance y plazo real de retención |
| OpenCode | b337d116106791f40873872788b24befca4e1736; 2026-12-21 03:03:00; opencode.md, Mecanismos, Agents/steps | D: roles y sesión; límite documentado de pasos y resumen terminal | U: recibo durable acreditado | D: sesión y contador de pasos; U: retención efectiva |
| MCP Agent Mail Rust | 7152bcfcbfc91c35888c5947aab5d6bcafd57abf; 2026-12-20 13:51:58; mcp-agent-mail.md, Mecanismos, Getting started | D: registro de proyecto, bandeja e hilos | D: acuse de destinatario; I: alcance informativo del acuse | D: historial consultable y archivo Git/SQLite; U: retención efectiva y efectos |
| Symphony | be10a1b79df723d6d7612b5651c8522704dafb2e; 2026-09-15 22:12:07; symphony.md, Mecanismos, SPEC §§7.2–7.3, 8.4–8.5, 17.4, 18.2 | D: estado del tracker y cola de reintentos diferenciados | U: recibo durable acreditado | D: espacio por issue y versión de política; U: retención efectiva |
| ACP | 0514d64fa228df0b9def0446829d49046fc2e0f4; 2026-12-16 13:43:30; acp.md, Mecanismos, Session setup y Prompt turn | D: sesión y flujo de actualizaciones; resultado terminal | U: recibo durable acreditado | D: sesión asociada al directorio y carga opcional declarada; U: retención efectiva |
| A2A | bdd9c9edfaeb11c33714fee059bd73c65ddda4d9; 2026-12-15 13:25:52; a2a.md, Mecanismos, SPEC §§3.3.1, 3.4–3.5 | D: estados, consultas y actualizaciones | U: prueba de efecto terminal | D: identificadores de contexto, tarea y mensaje; U: retención efectiva |
| Temporal | 498fe258b86612f1001b8aebc0567997ab634265; 2026-12-18 23:37:14; temporal.md, Mecanismos, Idempotency, Activity retry policy, Best practices | D: señales de progreso y posibilidad declarada de repetición de actividades | U: prueba de efecto único | D: política de reintentos documentada; U: retención y efecto real |

## Dimensiones del plano A

COS se limita a revisar estos siete registros ya disponibles. MAD significa madurez de lo declarado, sin inferir la madurez operativa. LIC-INF-TOS conserva lo informado por la evaluación, con condiciones efectivas U. DOM identifica pertinencia documental (I). EVI distingue evidencia declarativa (D) de resultados efectivos (U).

| Donante | COS | MAD | LIC-INF-TOS | DOM | EVI: blob de evaluación |
|---|---|---|---|---|---|
| Codex | D: 1 registro | D: hilo | D: Apache-2.0; U: condiciones efectivas | I: identidad de estado | 217bd2efec87b7d8054559a375d844846f4ea08f |
| OpenCode | D: 1 registro | D: sesión | D: MIT; U: condiciones efectivas | I: distinguir estado de resultado | 372e131ab08f14a191c66075af7b0ad73bb1f44a |
| MCP Agent Mail Rust | D: 1 registro | D: acuse | D: MIT y restricciones consignadas de OpenAI/Anthropic; U: condiciones efectivas | I: alcance de acuse | 8184ecb7722f2e13f08a57584ca8c9e91d681794 |
| Symphony | D: 1 registro | D: SPEC | D: Apache-2.0; U: condiciones efectivas | I: estado de tracker | a3e5f31e3f265cfe8b88b9d870816090c23206d8 |
| ACP | D: 1 registro | D: protocolo | D: Apache-2.0; U: condiciones efectivas | I: distinguir actualización de terminal | 8f6ffbbf06eb8973879b5c4b7994df68f1d2e5b3 |
| A2A | D: 1 registro | D: SPEC | D: Apache-2.0; U: condiciones efectivas | I: identidad y estado declarado | 11a7fc30e42b119ec1ff4d88e0c9ed7d62683b4d |
| Temporal | D: 1 registro | D: documentación | D: MIT (servidor); U: condiciones efectivas | I: diferenciar progreso de efecto | 2f8dfc6581bdd492b118a85c96c186aacdb4eb6c |

## Plano B y límites

Una comprobación estática puede verificar presencia única de las siete fuentes, correspondencia entre blobs, fechas, pins y secciones citadas, y ausencia de celdas sin dictamen. Los resultados de operación, retención, runtime y latencia quedan U. No se han invocado donantes, modelos, servicios ni conexiones. No se han manipulado datos de terceros ni divulgado información. Ficha abierta a revisión independiente; su centinela sigue vigente.
