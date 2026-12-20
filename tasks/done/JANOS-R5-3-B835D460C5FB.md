---
id: "JANOS-R5-3-B835D460C5FB"
kind: "debt"
title: "The command limit: the ceiling feeds `build_command_run`'s clamp (default 10 min becomes 20) and Claude Code's `BASH_DEFAULT_TIMEOUT_MS` / `BASH_MAX_T…"
status: "done"
closed_at: "2026-12-19"
severity: "P2"
efecto: "codigo"
tipo_tarea: "desarrollo_normal"
madurez: "lista"
depende_de: []
close_check: {"cmd": "bash -c 'output=$(cargo +stable test --offline -p craft-anything-engine build_command_timeout_defaults_to_twenty_minutes 2>&1); status=$?; printf '\"'\"'%s\\n'\"'\"' \"$output\"; test \"$status\" -eq 0 && grep -Eq \"test result: ok[.] [1-9][0-9]* passed\" <<< \"$output\"'", "expect": "exit_zero"}
owns: ["crates/ai/src/cli_agents/grants.rs", "crates/ai/src/cli_agents/mod.rs", "crates/engine/src/tools/build_tools.rs", "crates/engine/src/settings.rs", "crates/engine/src/workspace.rs", "docs/schemas/craft.schema.json", "crates/ai/src/rebuild/mod.rs", "crates/ui-egui/src/demo.rs", "tasks/done/JANOS-R5-3-B835D460C5FB.md"]
roadmap_group: "R5.3"
roadmap_line: 604
triage: "viable"
---

## Fuente

`docs/ROADMAP.md:604` (R5.3)

> The command limit: the ceiling feeds `build_command_run`'s clamp (default 10 min becomes 20) and Claude Code's `BASH_DEFAULT_TIMEOUT_MS` / `BASH_MAX_TIMEOUT_MS`. A command that times out tells the builder how long it ran, that it may ask for up to the ceiling if the work is real, and that a search of the whole disk, a watcher or a server never ends. `grants.rs` records, for each agent, whether its shell is limited by us, by itself, or not at all

## Triaje

agent_env usa default 1200 s para builder pero techo 8 h; build_tools.rs:548 usa default 600 s y clamp 7200. grants.rs aún requiere acreditar declaración shell.

## Criterio de cierre

Default 20 min, máximo configurado, mensajes y declaración de cobertura por agente; probar clamp y env.

La prueba focal discrimina el defecto en la base y pasa en el candidato. Véase la evidencia de cierre.

## Alcance del candidato

El techo predeterminado persistente vive en Settings (7200 s); el proyecto puede sustituirlo en `craft.json`, hasta 28800 s. Ambos alimentan el ejecutor host y el lanzamiento del builder Claude Code. Se amplían las rutas por la propagación del valor y la compatibilidad de los constructores de `Manifest`. El diseño de interfaz para elegir límites corresponde a la ficha separada del roadmap. La tabla distingue el límite configurado por el host de los agentes cuya integración sólo acredita avisos de ejecución prolongada. El entorno remoto explícito conserva el techo de Claude Code.

Validación agrupada: prueba focal de `build_command_timeout_defaults_to_twenty_minutes` (engine) y de `an_agent_over_ssh_gets_its_effort_on_the_other_computer` (AI), más `the_table_shows_every_adapter_and_the_plain_one` (AI), suites agrupadas por componente.

OWNS ampliado con `docs/schemas/craft.schema.json` para publicar el esquema derivado del nuevo campo opcional `Manifest.command_ceiling_secs`. Se corrige el fallo de `workspace::tests::the_published_schema_is_current` detectado en la validación agrupada. Se verifica con el binario ya compilado, sin otra compilación del producto.

## Evidencia de cierre

Candidato de producto `e8b6232a133a4af3e463e86778e00eb160f53295`. Evidencia de las focales y suites agrupadas por componente en [tasks/evidence/JANOS-R5-3-B835D460C5FB/validation.md](../evidence/JANOS-R5-3-B835D460C5FB/validation.md).
