---
id: "JANOS-R5-3-D1E8B4DD208C"
kind: "debt"
title: "Hold the limit in each backend: the built-in API loop reserves each request's worst case (estimated input plus `max_tokens`, compaction and retries in…"
status: "done"
closed_at: "2026-12-24"
closure_type: "duplicate"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["crates/ai/src/agent.rs", "crates/ai/src/billing.rs", "crates/ai/src/cli_agents/**", "crates/ai/src/openai.rs", "tasks/backlog/JANOS-R5-3-D1E8B4DD208C.md"]
roadmap_group: "R5.3"
roadmap_line: 526
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:526` (R5.3)

> Hold the limit in each backend: the built-in API loop reserves each request's worst case (estimated input plus `max_tokens`, compaction and retries included) in a per-project ledger under a file lock (builds run in their own process, #1972), and settles it against the real cost. Claude Code on an API key gets the rest of the budget as `--max-budget-usd`. Other agents are checked between turns, and the app says one turn may go over

## Triaje

Depende del contrato de presupuesto línea 520; contabilidad concurrente, reserva y adaptadores requieren integración coordinada.

## Criterio de cierre

- Mantener un ledger por proyecto bajo lock de archivo, compartido entre los procesos de construcción. Antes de una llamada API interna, reservar su peor coste admisible (entrada estimada, `max_tokens`, compactaciones y reintentos incluidos); liquidar contra el coste real y conservar la identidad del intento. Verificar y reservar atómicamente frente al saldo y otras reservas en vuelo, impedir sobreasignación concurrente y reconciliar una reserva pendiente tras fallo o reinicio sin volverla saldo disponible mientras el cargo siga incierto.
- Registrar incrementos de uso por proyecto, goal, despacho, proveedor/modelo, llamada e intento cuando haya identidad suficiente. Deducir deltas de contadores acumulados dentro de su mismo ámbito, deduplicar eventos repetidos o reordenados y reconocer reinicios de contador con identidad nueva. La reconstrucción por replay y la liquidación repetida producen el mismo ledger y los mismos totales, sin volver a sumar historial de una compactación o respuesta retransmitida. Las llamadas de compactación y reintentos que sí consuman recursos se incorporan por separado al ámbito correspondiente.
- Conservar entrada total y, cuando el proveedor los comunique, entrada nueva y caché leída/escrita, salida y tokens de razonamiento. Respetar la semántica de cada proveedor: un subconjunto incluido en un total no se suma otra vez. Diferenciar contadores medidos, estimados y desconocidos; la información ausente, una desconexión o un intento sin recibo se muestran como desconocidos o parciales, nunca como cero acreditado. Registrar origen y cobertura de los datos usados para calcular coste y supervisión.
- El límite monetario del proyecto funciona con independencia de ciclos, tiempo o avance ([R2.11](JANOS-R2-11-CEC472B90DEA.md)). Aplica a API keys según la decisión R5.3, preserva las estimaciones visibles de suscripción/local sin cargarlas a ese presupuesto y mantiene aparte el presupuesto de activos. Con el límite activo, precio o uso facturado desconocido detiene y pide decisión; en Auto detiene y explica. Ante saldo insuficiente no se emite una llamada nueva sin autorización del usuario. Claude Code con API key recibe el presupuesto restante como `--max-budget-usd`; los demás agentes se verifican entre turnos y se informa el posible exceso de un turno previsto en el roadmap, sin prometer una garantía de límite dentro de turnos que el adaptador no controla.
- Mostrar métricas reconciliables por goal/despacho y agregado de proyecto/proveedor: llamadas e intentos, tokens por categoría con cobertura, reservas en vuelo, gasto liquidado y saldo, discrepancias y razón de parada. Facilitar los deltas y sus intervalos al supervisor R2.11 para medir consumo sin avance; la métrica no sustituye la guarda monetaria.
- Demostrar con fixtures deterministas y replay la equivalencia de eventos incrementales y acumulados, duplicados, reordenación, compactación, reintento con/sin recibo, desconexión, reinicio y coberturas parciales. Probar concurrencia real entre procesos con presupuesto insuficiente para ambas reservas, liquidación parcial y duplicada, crash con reserva en vuelo, límite alcanzado con avance, precio/uso desconocido y contratos de Claude Code y adaptadores entre turnos. Acreditar reconciliación de importes y deltas con recibos sintéticos por caso.

## Referentes públicos

- [OpenAI Agents SDK — Usage](https://openai.github.io/openai-agents-python/usage/): consumo agregado y por llamada, desglose de caché y razonamiento, compactación, reintentos y recibos parciales.
- [AutoGen — Termination](https://microsoft.github.io/autogen/stable/user-guide/agentchat-user-guide/tutorial/termination.html): límites de tokens dependientes de los datos que efectivamente reportan los agentes.

Son referencias de diseño. Ledger, adaptadores, medición y validación descritos requieren desarrollo futuro; permanece bloqueada por el contrato de presupuesto e integración coordinada.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.

## Cierre

Cerrada como duplicada: upstream ya resolvió este punto del roadmap en `8cf0c5dd` (#2908): el límite de gasto se aplica solicitud por solicitud y a los agentes que cobran a una clave. El cierre cubre el punto del roadmap; no acredita uno por uno los criterios ampliados de esta ficha.
