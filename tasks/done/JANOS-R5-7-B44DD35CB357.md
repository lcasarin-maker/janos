---
id: "JANOS-R5-7-B44DD35CB357"
kind: "debt"
title: "After that, 1,347 of the 1,630 name groups left ambiguous hold one symbol at several addresses in one build (a local copy per codegen unit): pair copi…"
status: "done"
closed_at: "2026-12-20"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-analysis duplicate_symbols_pair_only_when_bytes_match 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/analysis/src/function_match.rs", "crates/analysis/tests/**", "tasks/done/JANOS-R5-7-B44DD35CB357.md"]
roadmap_group: "R5.7"
roadmap_line: 1104
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:1104` (R5.7)

> After that, 1,347 of the 1,630 name groups left ambiguous hold one symbol at several addresses in one build (a local copy per codegen unit): pair copies whose bytes agree, or say they're copies. `hex_encode` → `_git_oid_tostr` is now a low-confidence structure pair (the new build inlined `hex_encode`)

## Triaje

function_match.rs gestiona nombres ambiguos; evidencia de copias idénticas en comparación propia.

## Criterio de cierre

Emparejar solo copias con bytes iguales o etiquetar copias; preservar ambigüedad incompatible y evitar falsa confianza.

La prueba focal propuesta debe existir y fallar en la base antes de acreditar el candidato.

## Evidencia de cierre

Identifica copias con bytes iguales sin borrar la ambigüedad de las incompatibles. La prueba discriminó la etiqueta ExactName frente a IdenticalBytes. Analysis 298 PASS.

Véase [validación](../evidence/JANOS-R5-7-B44DD35CB357/validation.md).
