---
id: "JANOS-R2-8-BEAAC4D4BB74"
kind: "debt"
title: "One lock for every save of `craft.json`. A save of the person's fields re-reads the file and then writes it, and a save from another process between t…"
status: "done"
closed_at: "2026-12-24"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-engine concurrent_manifest_writers_preserve_person_changes_and_lower_budget 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/rebuild/mod.rs", "crates/ai/src/rebuild/tests.rs", "crates/ai/src/rebuild/tools.rs", "crates/engine/src/workspace.rs", "tasks/backlog/JANOS-R2-8-BEAAC4D4BB74.md"]
roadmap_group: "R2.8"
roadmap_line: 2075
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:2075` (R2.8)

> One lock for every save of `craft.json`. A save of the person's fields re-reads the file and then writes it, and a save from another process between the two is lost: an agent lowering the asset budget could replace a still lower one the person saved in that moment. Every writer takes one project file lock for the read and the write (review of #2773)

## Triaje

Candidato local con criterio discriminante; rutas preliminares a reconciliar al despachar. Inventariar todos los escritores reales de craft.json y serializar transacción read-modify-write; carrera determinista de dos procesos conserva edición humana y menor presupuesto, evidencia de control negativo. Comando propuesto para regresión nueva; requiere implementación y demostrar que efectivamente se ejecuta la prueba.

## Criterio de cierre

Inventariar todos los escritores reales de craft.json y serializar transacción read-modify-write; carrera determinista de dos procesos conserva edición humana y menor presupuesto, evidencia de control negativo.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.

## Cierre

Integrada en `dd2678f6`. El `close_check` literal terminó con código 0 (3 pruebas pasadas) sobre `ee580349`.
