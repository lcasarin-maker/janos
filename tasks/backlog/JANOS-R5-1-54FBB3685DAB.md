---
id: "JANOS-R5-1-54FBB3685DAB"
kind: "debt"
title: "After it ships, close what it fixes: #166, #346, #420, #478. #74, #104 and #222 give no detail, so they may have another cause: keep them open until t…"
status: "blocked"
severity: "P2"
efecto: "codigo"
tipo_tarea: "rutinario"
madurez: "idea"
depende_de: []
close_check: {"cmd": "echo COULD_NOT_RUN: seguimiento de incidencias y validación de casos en release publicada pendientes; exit 2", "expect": "exit_zero"}
owns: ["tasks/backlog/JANOS-R5-1-54FBB3685DAB.md"]
roadmap_group: "R5.1"
roadmap_line: 117
triage: "blocked"
---

## Fuente

`docs/ROADMAP.md:117` (R5.1)

> After it ships, close what it fixes: #166, #346, #420, #478. #74, #104 and #222 give no detail, so they may have another cause: keep them open until their fixes are validated against the published release, following `docs/releasing.md`. Ask #201 whether `3861132` (#379) ended its early compression (a guess at the link)

## Triaje

La publicación de la línea 110 ya se cumplió. La revisión independiente verificó que [v0.7.0](https://github.com/storytold/craft-anything/releases/tag/v0.7.0) se publicó el 8 de diciembre de 2026 como Latest, con etiqueta en `147ae6fec8af767c5e90dc190794c2610431d52e`. Según `docs/releasing.md`, debe cotejarse el arreglo con la etiqueta publicada y el resultado del caso informado. Fotografía del seguimiento:

- [#166](https://github.com/storytold/craft-anything/issues/166), [#346](https://github.com/storytold/craft-anything/issues/346) y [#420](https://github.com/storytold/craft-anything/issues/420) siguen abiertas. Las solicitudes de evidencia con v0.7.0 del 8 de diciembre ([#166](https://github.com/storytold/craft-anything/issues/166#issuecomment-7525688265), [#346](https://github.com/storytold/craft-anything/issues/346#issuecomment-7525689193), [#420](https://github.com/storytold/craft-anything/issues/420#issuecomment-7525688722)) aún carecen de respuesta. También constan como ancestros de la etiqueta los cambios [#198](https://github.com/storytold/craft-anything/pull/198) (`3f158878`), [#414](https://github.com/storytold/craft-anything/pull/414) (`0748ef1b`), [#173](https://github.com/storytold/craft-anything/pull/173) (`d69d9e66`) y [#1001](https://github.com/storytold/craft-anything/pull/1001) (`827fdb79`). Su inclusión acredita disponibilidad, por sí sola no acredita los síntomas informados.
- [#478](https://github.com/storytold/craft-anything/issues/478) figura cerrada como completada. El cambio [#471](https://github.com/storytold/craft-anything/pull/471), `1e8f6616`, está incluido en v0.6.0 y v0.7.0. El [comentario sobre migración](https://github.com/storytold/craft-anything/issues/478#issuecomment-6742472512) delimita el alcance del arreglo y debe conservarse al evaluar casos previos.
- [#74](https://github.com/storytold/craft-anything/issues/74) y [#104](https://github.com/storytold/craft-anything/issues/104) permanecen abiertas. [#222](https://github.com/storytold/craft-anything/issues/222) se cerró como no planificada por falta de información ([comentario](https://github.com/storytold/craft-anything/issues/222#issuecomment-7799171895)); el cierre administrativo no acredita corrección.
- [#201](https://github.com/storytold/craft-anything/issues/201) continúa abierta; ya se [consultó](https://github.com/storytold/craft-anything/issues/201#issuecomment-6567538699) si el cambio [#379](https://github.com/storytold/craft-anything/pull/379), `3861132c`, resolvió su síntoma. Falta confirmación.

El bloqueo actual es obtener y contrastar la evidencia de los casos aún sin validar en la release publicada, y resolver el seguimiento pendiente. No se han realizado acciones externas sobre estas incidencias.

## Criterio de cierre

Cerrar únicamente tickets acreditados en la release y consultar #201.

Falta una comprobación ejecutable del seguimiento y las validaciones pendientes. El centinela conserva el bloqueo hasta disponer de la evidencia que exige el criterio.
