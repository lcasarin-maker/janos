# Harvest Lens — matriz documental privada

Evaluación antecedente de Delfos, commit `9eb9ac41d8907267b3b04331a4196c3e581204d3`. Fecha registrada en la evaluación: 2026-12-21 UTC. La matriz sintetiza descripciones, con D = documentado, I = inferencia expresamente separada, U = desconocido. D no acredita comportamiento ejecutado. No se invocaron asistentes ni se realizaron consultas externas para esta conciliación.

## Índice de casos

| Columna | Ficha | Mecanismo |
|---|---|---|
| 1 | [JANOS-HARVEST-F63E85C39D5F](../../done/JANOS-HARVEST-F63E85C39D5F.md) | Procedencia e identidad |
| 2 | [JANOS-HARVEST-6BA7B71D29B2](../../done/JANOS-HARVEST-6BA7B71D29B2.md) | Consentimiento, alcance y aislamiento declarado |
| 3 | [JANOS-HARVEST-4056EA9B76FD](../../done/JANOS-HARVEST-4056EA9B76FD.md) | Estado, recibos y evidencia |
| 4 | [JANOS-HARVEST-8C74367EB619](../../done/JANOS-HARVEST-8C74367EB619.md) | Interrupción y recuperación como contrato documental |
| 5 | [JANOS-HARVEST-56BB59AD292C](../../done/JANOS-HARVEST-56BB59AD292C.md) | Compatibilidad, licencia y mantenimiento |
| 6 | [JANOS-HARVEST-C84879F70C55](../../done/JANOS-HARVEST-C84879F70C55.md) | Calidad y privacidad |

## Fuentes fijadas

Todas las rutas siguientes pertenecen al commit de Delfos indicado, bajo `tasks/evidence/ATENEA-COORDINACION-ESTADO-DEL-ARTE-01/`. Secciones de contraste: Fuentes, Mecanismos, Limitaciones y Plano A de cada donante; matriz.md y su sección Actividad y recepción de contribuciones (Plano A), informe.md y vigilancia.md.

| Donante | Registro | Pin del donante | Fecha del registro |
|---|---|---|---|
| Codex | `codex.md` | `a427ba2e55fe4f5e968a9e7a9f7ba48a0d952ca1` | 2026-12-21 UTC (antecedente) |
| OpenCode | `opencode.md` | `b337d116106791f40873872788b24befca4e1736` | 2026-12-21 UTC (antecedente) |
| MCP Agent Mail Rust | `mcp-agent-mail.md` | `7152bcfcbfc91c35888c5947aab5d6bcafd57abf` | 2026-12-21 UTC (antecedente) |
| Symphony | `symphony.md` | `be10a1b79df723d6d7612b5651c8522704dafb2e` | 2026-12-21 UTC (antecedente) |
| ACP | `acp.md` | `0514d64fa228df0b9def0446829d49046fc2e0f4` | 2026-12-21 UTC (antecedente) |
| A2A | `a2a.md` | `bdd9c9edfaeb11c33714fee059bd73c65ddda4d9` | 2026-12-21 UTC (antecedente) |
| Temporal | `temporal.md` | `498fe258b86612f1001b8aebc0567997ab634265` | 2026-12-21 UTC (antecedente) |

## Reconciliación por mecanismo

La matriz común tiene un OWN compartido entre las seis fichas y su escritura se serializa.

| Donante | 1 Procedencia | 2 Consentimiento | 3 Estado | 4 Recuperación | 5 Compatibilidad | 6 Calidad y privacidad |
|---|---|---|---|---|---|---|
| Codex | D: roles e hilos documentados; U identidad externa durable. | D: límites declarados y sandbox heredado; U aislamiento independiente. | D: estado de hilos; U recibos durables. | D: interrupción descrita; U recuperación durable. | D: Apache-2.0; recepción externa excluida en antecedente. | U: calidad, privacidad efectiva y tiempos no medidos. |
| OpenCode | D: agentes configurables; U identidad durable. | D: permisos declarados y herencia; U aislamiento efectivo. | D: sesiones descritas; U durabilidad. | U: recuperación efectiva y correspondencia de compilación. | D: MIT según antecedente; verificación condicionada. | U: resultados y privacidad efectiva. |
| MCP Agent Mail Rust | D: identidad y mensajes documentados. | D: reservas consultivas; U garantías independientes. | D: ACK y archivo descritos; U retención efectiva. | U: recuperación durable verificada. | D: MIT con Rider OpenAI/Anthropic; contribución externa excluida. | U: calidad y privacidad efectiva. |
| Symphony | D: vínculo al tracker y workspace descrito. | D: workspace declarado; U garantía de aislamiento. | D: tracker descrito; U persistencia efectiva. | D: reintento documentado; U efectos y recuperación efectiva. | D: Apache-2.0; U mantenimiento reciente y recepción externa. | U: calidad y privacidad efectiva. |
| ACP | D: negociación y sesiones; U identidad externa durable. | D: autenticación declarada; U aislamiento efectivo. | D: sesión descrita; U recibo durable. | D: cancelación descrita; U recuperación durable. | D: Apache-2.0. | U: calidad y privacidad efectiva. |
| A2A | D: Agent Card e identificadores descritos. | U: consentimiento y aislamiento efectivos. | D: estados descritos; U recibos durables. | D: cancelación descrita, deduplicación opcional; U recuperación efectiva. | D: Apache-2.0. | U: calidad y privacidad efectiva. |
| Temporal | U: identidad de asistente y procedencia de resultado. | U: consentimiento y aislamiento de asistentes. | D: actividades y heartbeat descritos; U efecto único. | D: reintento descrito, intentos físicos pueden repetirse; U efecto único. | D: MIT. | U: calidad y privacidad efectiva. |

## Dimensiones de evaluación

- COS: evaluación documental, sin coste de ejecución ni latencia medidos.
- MAD: la declaración documentada permite clasificar el alcance; estabilidad y comportamiento real quedan desconocidos.
- LIC-INF-TOS: verificar condiciones declaradas en la columna 5 y el registro de cada donante; cualquier hueco permanece U.
- DOM: las seis columnas delimitan pertinencia documental; ninguna equivalencia de mecanismos implica compatibilidad efectiva.
- EVI: siete registros con pin, fecha y secciones; no se atribuye resultado empírico.

## Inventario pasivo local

Consulta de presencia en PATH mediante `command -v`, sin invocación:

| Asistente | Resultado literal normalizado |
|---|---|
| Antigravity | `/snap/bin/antigravity` |
| Grokbot | No localizado en PATH |
| Gemini CLI | No localizado en PATH (`gemini`) |
| Claude Code | `${HOME}/.local/bin/claude` |
| Codex | `${HOME}/.local/bin/codex` |
| OpenCode | `${HOME}/.opencode/bin/opencode` |
| Orca | No localizado en PATH |

La presencia en PATH no acredita versión, configuración, permisos ni disponibilidad de servicio. La ausencia en PATH no acredita ausencia de una aplicación gráfica ni de una instalación por otra vía. MCP Agent Mail Rust, Symphony, ACP, A2A y Temporal no fueron invocados ni se comprobó disponibilidad runtime.

## Estado y límites

Las seis columnas cuentan con siete fuentes cotejadas y dictamen independiente sin hallazgos P0–P3. Sus fichas documentales incorporan el comprobador local de integridad y el [recibo común](cierre-documental.md); los informes conservan los bytes revisados, incluidos sus estados históricos. Plan A: cotejo documental por un revisor independiente. Plan B: si hay hueco, plantear únicamente comparación de documentos o registros sintéticos sin acciones. Antecedentes JANOS-12-HARVEST y JANOS-DONANTE-SYMPHONY-01; JANOS-15-GOLD-CASE supersedido. Sin resultados de ejecución, latencia, garantía de aislamiento o calidad real. Sin publicación ni divulgación externa.
