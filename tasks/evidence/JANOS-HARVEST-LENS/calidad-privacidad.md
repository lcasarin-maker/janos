# Calidad y privacidad — dictamen documental de C84879F70C55

La evaluación usa los siete registros fijados en Delfos, commit `9eb9ac41d8907267b3b04331a4196c3e581204d3`, bajo `tasks/evidence/ATENEA-COORDINACION-ESTADO-DEL-ARTE-01/`, y la columna 6 de la matriz común. Las fechas corresponden a la consulta registrada (2026-12-21 UTC). D identifica una declaración documentada, I una inferencia delimitada y U un dato desconocido. Los pins identifican fuentes documentales; no acreditan una instalación ni acreditan el comportamiento de un servicio.

| Fuente, pin y fecha | Secciones del registro fijado | Calidad documentada | Privacidad declarada y límite de divulgación | Límites de medición |
|---|---|---|---|---|
| Codex — `a427ba2e55fe4f5e968a9e7a9f7ba48a0d952ca1` — 2026-12-21 UTC | `codex.md`, Plano A, Mecanismos, Limitaciones | D separación de contextos documentada; U calidad efectiva | D restricciones heredadas declaradas; U aplicación efectiva y política de retención. I no atribuir confidencialidad a esa declaración | U sin prueba viva, build correspondiente ni cuotas medidas |
| OpenCode — `b337d116106791f40873872788b24befca4e1736` — 2026-12-21 UTC | `opencode.md`, Plano A, Mecanismos, Limitaciones | D documentación V2; U correspondencia con implementación y calidad efectiva | U permisos efectivos y garantías de privacidad; I la documentación sola no acredita aislamiento | U sin despacho ensayado, coste ni cuotas medidos |
| MCP Agent Mail — `7152bcfcbfc91c35888c5947aab5d6bcafd57abf` — 2026-12-21 UTC | `mcp-agent-mail.md`, Plano A, Mecanismos, Limitaciones | D reporte del proveedor de 60 agentes y 8090 envíos reconocidos sin pérdidas; U replicación independiente | D contenido sensible, retención y cifrado considerados en la documentación; U garantías y práctica efectiva. I no convierte el reporte de calidad en evidencia de privacidad | U robustez independiente y rendimiento actual; cifras exclusivamente declaradas por su fuente |
| Symphony — `be10a1b79df723d6d7612b5651c8522704dafb2e` — 2026-12-21 UTC | `symphony.md`, Plano A, Mecanismos, Limitaciones; especificación §§7, 8, 17, 18 | D especificación fijada y evaluación documental previa del mismo pin; U calidad efectiva | I un gestor externo puede contener material privado; U política de divulgación y privacidad efectiva | U no se midió rendimiento ni latencia |
| ACP — `0514d64fa228df0b9def0446829d49046fc2e0f4` — 2026-12-21 UTC | `acp.md`, Plano A, Mecanismos, Limitaciones | D versión documental v1 estable; U correspondencia con una release y recibos efectivos | D autenticación descrita; I proteger credenciales y sesiones es una precaución local; U aislamiento real y garantía de confidencialidad | U sin agente en ejecución, coste ni cuotas medidos |
| A2A — `bdd9c9edfaeb11c33714fee059bd73c65ddda4d9` — 2026-12-21 UTC | `a2a.md`, Plano A, Mecanismos, Limitaciones; especificación 1.0.0 §§3.3–3.5, 13 | D especificación 1.0.0; U calidad efectiva | D seguridad y autenticación documentadas; I el alcance de un estándar no acredita política de proveedor; U privacidad y retención efectivas | U sin servicios activos ni mediciones de ejecución |
| Temporal — `498fe258b86612f1001b8aebc0567997ab634265` — 2026-12-21 UTC | `temporal.md`, Plano A, Mecanismos, Limitaciones; Activity Definition | D concepto de durabilidad descrito; U correspondencia con versión concreta del servidor y resultado efectivo | I almacenamiento y permisos del destino requieren evaluación separada; U política de privacidad citada y aplicación efectiva | U sin servidor montado ni medidas de infraestructura, latencia o coste |

## Dimensiones de evaluación

| Fuente | COS | MAD | LIC-INF-TOS | DOM | EVI |
|---|---|---|---|---|---|
| Codex | D lectura acotada; U coste monetario | D referencia documental; U build | U retención efectiva | I pertinente para contraste de separación de contextos | D declaraciones; U calidad y privacidad efectivas |
| OpenCode | D lectura acotada; U coste real | D V2 documental; U implementación | U permisos efectivos y condiciones de divulgación | I comparación conceptual pertinente | D documentación; U mediciones |
| MCP Agent Mail | D lectura acotada; U coste real | D v0.3.41 documental; U réplica | U cumplimiento efectivo de privacidad y retención | I calidad declarada de intercambio de registros pertinente | D reporte del proveedor; U verificación independiente |
| Symphony | D lectura acotada; U coste real | D evaluación previa del pin; U ejecución | U divulgación efectiva del tracker | I límites documentales pertinentes | D especificación; U mediciones |
| ACP | D lectura acotada; U coste real | D v1 documental; U release correspondiente | U aislamiento y confidencialidad efectiva | I contraste conceptual pertinente | D descripción; U evidencia efectiva |
| A2A | D lectura acotada; U coste real | D 1.0.0 documental; U implementación | U privacidad y retención de cada proveedor | I contraste de responsabilidades pertinente | D especificación; U pruebas efectivas |
| Temporal | D lectura acotada; U coste de infraestructura | D Activity Definition; U versión de servidor | U política de privacidad y destino | I distinción entre garantías documentadas y resultado observado | D documentación; U mediciones |

La dimensión LIC-INF-TOS de esta ficha se limita a privacidad, información y condiciones acreditadas en los registros. El análisis específico de licencias y mantenimiento reside en el dictamen 56BB59AD292C. No se asignaron puntuaciones numéricas. La calidad y privacidad efectivas quedan U en los siete donantes.

## Plano B

Para mejorar la evidencia documental haría falta fijar una fuente adicional de política de privacidad, precisar su cobertura y comprobar estáticamente su correspondencia con cada versión evaluada; esa revisión requiere alcance y evidencia propios. Como ejercicio futuro de clasificación, una fila sintética que atribuya rendimiento a una fuente sin medición debe rechazarse. Ninguna de estas opciones exige ejecutar asistentes, conectarse a servicios ni manejar datos privados.

Reconciliación documental propuesta: 7/7 registros; cada fila identifica pin, fecha y secciones. Esta evaluación no realizó conexiones externas, divulgaciones, operaciones de producto ni mediciones de ejecución o latencia. La ficha conserva su estado y criterio hasta la revisión independiente.
