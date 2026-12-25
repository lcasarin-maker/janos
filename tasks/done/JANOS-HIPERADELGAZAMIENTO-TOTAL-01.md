---
id: "JANOS-HIPERADELGAZAMIENTO-TOTAL-01"
kind: "task"
title: "Hiperadelgazamiento y anticomplejidad total de janos (470k LOC Rust, pegamento Python/SH y consolidación de cola)"
status: "done"
closed_at: "2026-12-24"
severity: "P1"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
owns: ["tasks/backlog/JANOS-HIPERADELGAZAMIENTO-TOTAL-01.md", "tasks/done/JANOS-HIPERADELGAZAMIENTO-TOTAL-01.md", "tasks/evidence/JANOS-HIPERADELGAZAMIENTO-TOTAL-01/**"]
close_check: {"cmd": "bash -c 'set -eu; d=tasks/evidence/JANOS-HIPERADELGAZAMIENTO-TOTAL-01; test -s \"$d/auditoria-ponytail.md\"; test -s \"$d/plan-poda.md\"; test -s \"$d/marcador-ganancia.md\"'", "expect": "exit_zero"}
created: "2026-12-21"
---

## Línea base medida (2026-12-21)

Total versionado en `janos`: **474,281 LOC** en **1,205** archivos:
- Rust (`.rs`): **470,414 LOC**
- Shell (`.sh`): **1,966 LOC**
- Python (`.py`): **1,890 LOC** (deprecado bajo A5)
- JS (`.js`): **11 LOC**

## Encargo (política global A1–A5)

1. Ejecutar `/ponytail` sobre toda la base Rust (`470.4k LOC`) para localizar módulos muertos, restos de fork, abstracciones innecesarias y duplicación estructural, guardando el resultado en `tasks/evidence/JANOS-HIPERADELGAZAMIENTO-TOTAL-01/auditoria-ponytail.md`.
2. Consolidar en `tasks/evidence/JANOS-HIPERADELGAZAMIENTO-TOTAL-01/plan-poda.md` las fichas de poda por módulo (incluyendo retiro del pegamento Python/SH bajo A5 y saneamiento de las `199` fichas abiertas en `tasks/backlog/`).
3. Medir el recorte real con `wc -l` y `/ponytail-gain` en `tasks/evidence/JANOS-HIPERADELGAZAMIENTO-TOTAL-01/marcador-ganancia.md`.

## Cierre

Integrada en `b3e909af`. El `close_check` literal terminó con código 0: existen las tres evidencias exigidas. Es un cierre documental y no ejecuta pruebas.
