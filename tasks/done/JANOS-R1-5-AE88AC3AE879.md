---
id: "JANOS-R1-5-AE88AC3AE879"
kind: "debt"
title: "Ghidra before 12.1 ignores the memory setting: its `support/analyzeHeadless` fixes `MAXMEM=2G` and reads no variable (checked in Ghidra's published 11…"
status: "done"
closed_at: "2026-12-19"
severity: "P3"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "lista"
depende_de: []
close_check: {"cmd": "output=$(cargo +stable test --offline -p craft-anything-engine --test ghidra_memory legacy_headless -- --nocapture 2>&1); status=$?; printf \"%s\\n\" \"$output\"; test \"$status\" -eq 0 && printf \"%s\\n\" \"$output\" | grep -Eq \"test result: ok[.] ([2-9]|[1-9][0-9]+) passed\"", "expect": "exit_zero"}
owns: ["crates/engine/tests/ghidra_memory.rs", "crates/engines/src/ghidra/get.rs", "crates/engines/src/ghidra/mod.rs", "crates/engines/src/ghidra/tests.rs", "tasks/done/JANOS-R1-5-AE88AC3AE879.md"]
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

Avisar mediante progreso cuando el launcher stock antiguo fija MAXMEM=2G e ignora la configuración, incluso si se accede mediante wrapper. No emitir el aviso cuando el launcher usa la variable GHIDRA_HEADLESS_MAXMEM, incluidos condicionales con el valor fijo antes o después de la referencia.

La prueba focal debe cubrir launcher antiguo, ambos órdenes del launcher moderno y wrapper; debe ejecutar al menos dos pruebas. El rojo en la base y el verde del candidato quedaron acreditados por la prueba focal.

## Evidencia de cierre

Candidato `0c6a8f4d03dbc31d8358c200568a9a5c24850ee0`. Control negativo sobre `9353b7388462e31c11fff15bf9fbc04490d33926` (base `be45dc63`), código de salida 101.

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 15 ionice -c 3 env CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=${HOME}/projects/janos/target cargo +stable test --offline -p craft-anything-engine --test ghidra_memory legacy_headless_reports_ignored_heap -- --nocapture
assertion `left == right` failed: MAXMEM=2G: ["Ghidra is analysing the program (once per program; a big one can take hours)"]
  left: false
 right: true
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.08s
```

El candidato pasó la prueba con el mismo comando (código de salida 0, `test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.10s`). Para incluir el caso de wrapper, se reutilizó el ejecutable focal que produjo Cargo, sin nueva compilación:

```text
flock -x ${HOME}/scratch/delfos/.heavy-slot-2.lock nice -n 15 ionice -c 3 env CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=${HOME}/projects/janos/target ${HOME}/projects/janos/target/debug/deps/ghidra_memory-fb1f6dd338e12048 legacy_headless --nocapture
test legacy_headless_wrapper_reports_ignored_heap ... ok
test legacy_headless_reports_ignored_heap ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.10s
```

Los fixtures cubren los patrones de launchers antiguos, modernos y wrapper. No se lanzó Ghidra real.

Nota de representación de rutas. Se sustituyó únicamente el prefijo del directorio personal por `${HOME}`. El texto literal original se conserva en el commit local `6c26f08d10a7245bc03c481fbacea622db4faafb`, blob `f1d734b03be8d5be09d2b92d975434ca928fb8f2`. Las referencias a los recibos históricos se mantienen.
