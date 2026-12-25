---
id: "JANOS-R5-2-CFA695B5CF40"
kind: "debt"
title: "`i18n/awaiting.txt` is still one shared list that PRs append to, so two UI changes that each list strings awaiting translation still conflict there (#…"
status: "done"
closed_at: "2026-12-24"
severity: "P2"
efecto: "codigo"
tipo_tarea: "delicado"
madurez: "lista"
depende_de: []
close_check: {"cmd": "set -o pipefail; (out=$(cargo +stable test --offline -p xtask i18n_coverage::tests -- --test-threads=1 2>&1); rc=$?; printf \"%s\\n\" \"$out\"; [ \"$rc\" -eq 0 ] && printf \"%s\\n\" \"$out\" | grep -Eq \"test result: ok\\. [1-9][0-9]* passed\" && printf \"%s\\n\" \"$out\" | grep -Fq \"test i18n_coverage::tests::concurrent_awaiting_entries_are_preserved ... ok\" && printf \"%s\\n\" \"$out\" | grep -Fq \"test i18n_coverage::tests::combined_awaiting_keys_are_unique ... ok\" && printf \"%s\\n\" \"$out\" | grep -Fq \"test i18n_coverage::tests::invalid_awaiting_names_are_rejected ... ok\" && printf \"%s\\n\" \"$out\" | grep -Fq \"test i18n_coverage::tests::unreadable_awaiting_fragments_are_rejected ... ok\" && printf \"%s\\n\" \"$out\" | grep -Fq \"test i18n_coverage::tests::format_arguments_preserve_pending_translation_lookups ... ok\" && printf \"%s\\n\" \"$out\" | grep -Fq \"test i18n_coverage::tests::settings_row_labels_follow_their_translation_contract ... ok\")", "expect": "exit_zero"}
owns: ["xtask/src/i18n_coverage.rs", "docs/localization.md", "tasks/backlog/JANOS-R5-2-CFA695B5CF40.md", "tasks/evidence/JANOS-R5-2-CFA695B5CF40/", "crates/ui-egui/src/i18n/awaiting.txt", "crates/ui-egui/src/i18n/awaiting-fffa67884f1d637ab51dc0c54e5b8c05361e07a1b47312e081c035874d53f6e0.txt"]
roadmap_group: "R5.2"
roadmap_line: 434
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:434` (R5.2)

> `i18n/awaiting.txt` is still one shared list that PRs append to, so two UI changes that each list strings awaiting translation still conflict there (#1465)

## Triaje

awaiting.txt sigue como lista compartida, docs/localization.md enseña a añadir nuevas cadenas allí.

## Criterio de cierre

Evitar conflictos de edición simultánea mediante fragmentos independientes, conservar la lista histórica y documentar la unión determinista sin perder cadenas. Conservar los rechazos de claves ausentes sin declarar, entradas obsoletas y entradas ya traducidas en todos los catálogos; fallar si no se puede leer un fragmento o su nombre es inválido. La vía nueva deriva un nombre portable del namespace canónico del repositorio de contribución y del ref completo, separados sin ambigüedad; conserva aportaciones de forks con el mismo nombre de rama y evita colisiones de normalización.

## Prueba focal propuesta

La comprobación `xtask` consume tres aportaciones independientes con entradas distintas y repetidas, dos de ellas con el mismo ref en forks distintos, más la lista histórica. Conserva las comprobaciones de ausencia, obsolescencia, traducción completa y lectura.

El candidato incluye los controles conductuales, pendiente de ejecución y revisión independiente. El `close_check` comprueba la unión, la deduplicación exacta, el rechazo de nombres inválidos, el rechazo de fragmentos ilegibles y la conservación de las claves de traducción dentro de argumentos de `format!` y en los argumentos traducidos de `row` y `row_with_subtitle` de `settings_ui.rs` en el instrumento `xtask`. Por su impacto en CI se trata como delicado. Registra el rojo conductual en la base y el verde del candidato antes del cierre.

## Cierre

Integrada en `c3aa13b9`. El `close_check` literal terminó con código 0 (11 pruebas pasadas) sobre `ee580349`.
