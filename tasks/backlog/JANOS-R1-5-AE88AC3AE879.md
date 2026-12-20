---
id: "JANOS-R1-5-AE88AC3AE879"
kind: "debt"
title: "Ghidra before 12.1 ignores the memory setting: its `support/analyzeHeadless` fixes `MAXMEM=2G` and reads no variable (checked in Ghidra's published 11…"
status: "open"
severity: "P3"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-engine --test ghidra_memory legacy_headless_reports_ignored_heap 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/engine/tests/ghidra_memory.rs", "crates/engines/src/ghidra/mod.rs", "crates/engines/src/ghidra/tests.rs", "tasks/backlog/JANOS-R1-5-AE88AC3AE879.md"]
roadmap_group: "R1.5"
roadmap_line: 1337
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:1337` (R1.5)

> Ghidra before 12.1 ignores the memory setting: its `support/analyzeHeadless` fixes `MAXMEM=2G` and reads no variable (checked in Ghidra's published 11.0, 11.4, 11.4.2, 12.0 and 12.0.4 launchers; 12.1 and 12.1.4 read `GHIDRA_HEADLESS_MAXMEM`). Say so when an older Ghidra is in use, or start it another way that takes a heap

## Triaje

Candidato local con criterio discriminante; rutas preliminares a reconciliar al despachar. Detectar launcher Ghidra anterior a 12.1 por evidencia del launcher/version y emitir aviso de límite ignorado; fixture viejo y nuevo deben distinguirse. Actualmente headless solo configura GHIDRA_HEADLESS_MAXMEM. Comando propuesto para regresión nueva; requiere implementación y demostrar que efectivamente se ejecuta la prueba.

## Criterio de cierre

Detectar launcher Ghidra anterior a 12.1 por evidencia del launcher/version y emitir aviso de límite ignorado; fixture viejo y nuevo deben distinguirse. Actualmente headless solo configura GHIDRA_HEADLESS_MAXMEM.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.
