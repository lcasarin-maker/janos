---
id: "JANOS-R2-11-CEC472B90DEA"
kind: "debt"
title: "Goal stops: a number of cycles, and cycles that make no progress (R5.3's stops). A time limit counts active time, not time waiting for the person's an…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "tasks/backlog/JANOS-R2-11-CEC472B90DEA.md"]
roadmap_group: "R2.11"
roadmap_line: 2891
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:2891` (R2.11)

> Goal stops: a number of cycles, and cycles that make no progress (R5.3's stops). A time limit counts active time, not time waiting for the person's answer; a spending limit follows R5.3's decision

## Triaje

Depende de ejecución de goal 2885 y decisión R5.3 sobre gastos.

## Criterio de cierre

- Supervisar cada goal y despacho mediante eventos operativos asociados a su identidad y a la versión vigente del criterio. Acreditar progreso mediante una transición de estado efectiva, artefacto o resultado de comprobación nuevo y pertinente, o avance medible de un proceso identificado; el mero mensaje, heartbeat, sondeo o consumo no acredita avance. Registrar la última evidencia, el tiempo activo, la espera por respuesta de la persona (excluida del tiempo activo) y la espera técnica por separado.
- Distinguir espera externa acreditada (dependencia o solicitud pendiente, motivo e identidad verificables) y compilación o prueba viva con proceso y estado observables de rondas de espera/sondeo repetitivo sin cambio. Aplicar espera acotada y comprobar cambios de estado a intervalos configurables. La actividad legítima conserva sus controles de tiempo; un proceso vivo sin avance observable o una espera reiterada sin evidencia entra en la detección de estancamiento.
- Configurar y hacer observables los límites de ciclos, ciclos consecutivos sin avance, tiempo activo, espera técnica sin evidencia y consumo de tokens sin progreso. Medir este último mediante deltas por goal/despacho de [R5.3](JANOS-R5-3-D1E8B4DD208C.md); identificar réplicas, costes desconocidos y cobertura de la medición. El agotamiento del límite monetario independiente conserva la regla R5.3 aunque haya avance.
- Ante un estancamiento incipiente y antes de alcanzar cualquier límite duro, admitir una sola autocorrección determinista y reversible por episodio: sustituir sondeos por espera de eventos, deduplicar eventos o recuperar un checkpoint/compactar cuando proceda. Seleccionar la intervención según la evidencia y el presupuesto disponible, conservar los contadores y registrar durablemente el intento y su recibo. Evaluar el resultado en una ventana acotada cuya duración respete los límites vigentes. Sólo un avance operativo nuevo y verificable acredita recuperación y permite cerrar el episodio; la oscilación o repetición de estados no renueva el intento.
- Al alcanzar un límite duro, o si el estancamiento persiste, la autocorrección falla o no resulta admisible, suspender durablemente el goal, conservar checkpoint, identidad, motivo, evidencia y contadores, dejar de emitir turnos y sondeos y mostrar al operador qué condición disparó la suspensión. La suspensión sobrevive al reinicio y no habilita reintentos automáticos ni nuevos despachos. Reanudar sólo con autorización explícita, sobre el mismo estado y presupuesto reconciliado; cualquier cambio de límites debe ser visible y autorizado. La parada respeta el cierre seguro de operaciones en vuelo y la última escritura del transcript.
- Demostrar con secuencias sintéticas y replay determinista que la espera de la persona no agota el reloj activo, que una compilación con evidencia progresa, que una espera externa justificada permanece distinguible y que el sondeo repetitivo con consumo creciente activa el límite sin progreso. Cubrir umbrales configurables, falta de evidencia, gasto aunque haya avance, reinicio en estado suspendido, ausencia de reintentos automáticos y reanudación autorizada sin reiniciar contadores ni duplicar despachos. Demostrar recuperación real tras la autocorrección frente a oscilación o fracaso, el máximo de un intento por episodio incluso tras reinicio, conservación de contadores y suspensión inmediata al límite duro sin autocorrección ni reintento. Conservar trazas y resultados esperados/observados por caso.

## Referentes públicos

- [AutoGen — Termination](https://microsoft.github.io/autogen/stable/user-guide/agentchat-user-guide/tutorial/termination.html): condiciones acumulativas por delta de eventos y límites componibles de mensajes, tiempo y tokens.
- [Temporal — Detecting Activity failures](https://docs.temporal.io/encyclopedia/detecting-activity-failures): heartbeats asociados a actividades con detalle de progreso y timeout; el heartbeat por sí solo no prueba avance significativo.
- [LangGraph — Interrupts](https://docs.langchain.com/oss/javascript/langgraph/interrupts): checkpoint de interrupción y reanudación mediante entrada explícita; considerar replay e idempotencia.

Son referencias de diseño. La supervisión, suspensión y validación descritas requieren desarrollo futuro; permanece bloqueada por la ejecución del goal y la decisión de gastos.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
