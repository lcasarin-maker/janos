---
id: "JANOS-R5-4-0BEF54C8D7B2"
kind: "debt"
title: "A tokens-per-minute limit isn't covered by the request pacing (#668)"
status: "done"
closed_at: "2026-12-20"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-ai token_pacing_honours_tokens_per_minute 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/config.rs", "crates/ai/src/lib.rs", "crates/ai/src/pace.rs", "crates/ai/src/tests/requests.rs", "tasks/done/JANOS-R5-4-0BEF54C8D7B2.md"]
roadmap_group: "R5.4"
roadmap_line: 794
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:794` (R5.4)

> A tokens-per-minute limit isn't covered by the request pacing (#668)

## Triaje

pace.rs y BackendOptions solo muestran requests_per_minute; no TPM.

## Criterio de cierre

Limitar el ritmo de tokens estimados y medidos en una ventana de minuto mediante reserva y conciliación, respetando cancelación y abandono de turnos. Un techo de salida mayor al presupuesto reserva la ventana completa; la medición real puede excederla y demora solicitudes posteriores hasta que expire ese uso. El ritmo no modifica el techo de salida del proveedor.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.

## Evidencia de cierre

El control discrimina presupuesto compartido en construcción normal del modelo. Los casos privados positivos ejercitan expiración de uso y liberación de reserva al abandonar; no estaban en la base. Verifica techo normal 64k, uso medido excedente y efecto sobre solicitudes posteriores sin cambiar techo de salida del proveedor. AI 985 PASS.

Véase [validación](../evidence/JANOS-R5-4-0BEF54C8D7B2/validation.md).
