---
id: "JANOS-R3-12-7AABF741BFEE"
kind: "debt"
title: "Match `**/` ignore rules without repeatedly scanning each remaining path suffix, preserving nested, escaped and negated rule behavior (#2364). — claim…"
status: "done"
closed_at: "2026-12-20"
severity: "P3"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "lista"
depende_de: []
close_check: {"cmd": "check() { local expected=\"$1\" out rc; shift; out=$(\"$@\" 2>&1); rc=$?; printf '%s\\n' \"$out\"; [ \"$rc\" -eq 0 ] && grep -Fq \"test result: ok. $expected passed; 0 failed; 0 ignored;\" <<< \"$out\"; }; check 1 cargo +stable test --offline --locked -p craft-anything-analysis --lib js_source::tests::globstar_slash_checks_each_path_position_at_most_once -- --exact --nocapture --test-threads=1 && check 6 cargo +stable test --offline --locked -p craft-anything-analysis --test gitignore_pattern_rules -- --test-threads=1", "expect": "exit_zero"}
owns: ["tasks/done/JANOS-R3-12-7AABF741BFEE.md", "crates/analysis/src/js_source.rs", "crates/analysis/tests/gitignore_pattern_rules.rs"]
roadmap_group: "R3.12"
roadmap_line: 3279
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:3279` (R3.12)

> Match `**/` ignore rules without repeatedly scanning each remaining path suffix, preserving nested, escaped and negated rule behavior (#2364). — claimed: Afloat16, branch bugfix/r3.12-globstar-path-scan

## Triaje

Claim Afloat16 bugfix/r3.12-globstar-path-scan.

## Criterio de cierre

Titular acredita reducción de scans e invariantes glob.

El comando propuesto exige la prueba de reducción de visitas por posición y las seis regresiones de semántica glob (anidación, escape, negación, límites de segmentos y directorios ignorados) con 1/1 y 6/6 PASS respectivamente.

## Evidencia de cierre

El close_check completo pasó en el escaneo afectado del candidato local `21b52f27e91e04ec31bd529663e2f4d7042344ea`, que exige un nominal instrumental y seis regresiones semánticas. La mutación causal anterior acreditó la discriminación de visitas repetidas. Véanse [recibos y escaneo](../evidence/JANOS-R3-12-7AABF741BFEE/batch-validation.md). Cierre formal preparado; integración pendiente.
