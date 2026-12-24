---
id: "JANOS-R5-4-83A9CDA476F1"
kind: "debt"
title: "Before pictures reach a builder, bound a request's pictures as a whole (how many and their total size: `MAX_IMAGE_BYTES` bounds each one alone) and ke…"
status: "done"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-ai provider_request_rejects_excess_aggregate_image_bytes 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/agent.rs", "crates/ai/src/anthropic.rs", "crates/ai/src/model.rs", "crates/ai/src/openai.rs", "tasks/backlog/JANOS-R5-4-83A9CDA476F1.md"]
roadmap_group: "R5.4"
roadmap_line: 869
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:869` (R5.4)

> Before pictures reach a builder, bound a request's pictures as a whole (how many and their total size: `MAX_IMAGE_BYTES` bounds each one alone) and keep to each provider's own limits on a picture's size and dimensions (review of #1175)

## Triaje

Solo se ve límite por imagen MAX_IMAGE_BYTES; sumar límites de request y proveedor.

## Criterio de cierre

Asegurar cantidad, bytes totales y dimensiones por proveedor con rechazo determinista antes de envío.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.

## Cierre

- Commit `900a34ce`, revisión ciega `03af63aa` (`APROBADA`).
