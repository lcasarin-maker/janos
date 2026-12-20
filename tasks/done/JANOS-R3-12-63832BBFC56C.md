---
id: "JANOS-R3-12-63832BBFC56C"
kind: "debt"
title: "Read released Python 3.15 bytecode and its marshal frozen-dictionary constants, preserving the pre-release boundary and bounded code inventory (#2365)…"
status: "done"
closed_at: "2026-12-20"
severity: "P3"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "check() { local expected=\"$1\" out rc; shift; out=$(\"$@\" 2>&1); rc=$?; printf '%s\\n' \"$out\"; [ \"$rc\" -eq 0 ] && grep -Fq \"test result: ok. $expected passed; 0 failed; 0 ignored;\" <<< \"$out\"; }; check 3 cargo +stable test --offline --locked -p craft-anything-formats --lib pyc::tests::python315_ -- --test-threads=1", "expect": "exit_zero"}
owns: ["tasks/done/JANOS-R3-12-63832BBFC56C.md", "crates/formats/src/pyc.rs", "crates/formats/tests/fixtures/python315/fixtures.json", "crates/formats/tests/fixtures/python315/generate.py", "crates/engine/src/tools/python_tools.rs"]
roadmap_group: "R3.12"
roadmap_line: 3274
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:3274` (R3.12)

> Read released Python 3.15 bytecode and its marshal frozen-dictionary constants, preserving the pre-release boundary and bounded code inventory (#2365). — claimed: Afloat16, branch feature/r3.12-python315-bytecode

## Triaje

Claim Afloat16 feature/r3.12-python315-bytecode.

## Criterio de cierre

Titular acredita versión liberada, marshal y límites.

El comando propuesto exige los tres controles Python 3.15: lectura de versión liberada y constantes frozen-dictionary, referencias compartidas y cota del inventario, y frontera de prereleases/sucesor desconocido.

## Evidencia de cierre

Los tres nominales locales acreditados en el candidato `72a7a4676dbabb598d490a19ddf840913b6c481a` cubren las cláusulas del criterio. La suite Formats idéntica registra 2104 PASS, 0 FAIL, 10 ignored. Los blobs y el grafo de dependencias coinciden con la base local.

Revisado independientemente. Véase [conciliación y recibos literales](../evidence/JANOS-R3-12-63832BBFC56C/batch-validation.md). Cierre preparado en el candidato, condicionado al escaneo afectado y a su integración.
