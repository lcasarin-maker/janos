---
id: "JANOS-R2-2-C8EFCA43A733"
kind: "debt"
title: "Hermes, Devin and Antigravity still take the message in argv (`prompt_on_stdin`), and Aider still does over SSH, so a long one can pass Windows' comma…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: criterio ejecutable pendiente; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R2-2-C8EFCA43A733.md"]
roadmap_group: "R2.2"
roadmap_line: 1654
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:1654` (R2.2)

> Hermes, Devin and Antigravity still take the message in argv (`prompt_on_stdin`), and Aider still does over SSH, so a long one can pass Windows' command-line limit (#402). Aider over SSH needs the file written on the remote host. Hermes' `-z` takes its message only in argv; `hermes chat -Q --query-file -` reads it from stdin, but that is the chat path, not `-z`'s one-shot run (only `-z` marks the run unattended), so check what it prints and approves before moving to it. Devin documents `--prompt-file <FILE>` but not whether `-p` reads it; Antigravity's `-p` reportedly ignores stdin. Neither source is public, so both need a check on a real install

## Triaje

Hay subcaso Aider SSH, pero deuda conjunta exige confirmar interfaces de Hermes/Devin/Antigravity en instalaciones reales y política unattended.

## Criterio de cierre

Hay subcaso Aider SSH, pero deuda conjunta exige confirmar interfaces de Hermes/Devin/Antigravity en instalaciones reales y política unattended.

Falta acreditar un comando de cierre. Conserva la ficha abierta hasta contar con la evidencia requerida.
