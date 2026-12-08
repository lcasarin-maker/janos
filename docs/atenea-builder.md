# Diseño: Atenea como builder en la etapa Build (D10)

Documento específico del fork `lcasarin-maker/janos`. Sólo diseño y recomendación; la implementación queda para una ficha posterior tras decisión de Luis.

## Contexto

Según D10 (`~/projects/delfos/docs/janos/DISENO.md`), el fork `lcasarin-maker/janos` actúa como motor de desarrollo sobre el ciclo **Study → Build → Check → Refine** (`crates/ai/src/rebuild/mod.rs`), donde:

- **Study** analiza donantes/objetivos y produce el expediente/captura.
- **Build** genera o modifica el código del producto.
- **Check** y **Refine** verifican el resultado contra los criterios y deciden si iterar.

Actualmente, Build invoca un agente CLI directo mediante `CliSpec` y `AgentAdapter` (`crates/ai/src/cli_agents/`).

## Opciones evaluadas

### Opción A: Nuevo `AgentAdapter` en `crates/ai/src/cli_agents/adapters/`

Implementar `AteneaAdapter` bajo `AgentAdapter` para que `CliConversation` / `AcpConversation` lance `atenea` como si fuera un CLI de codificación (`claude-code`, `codex`, `opencode`).

- **Ventajas:**
  - Encaja sin cambios estructurales en `Rebuild::agent_spec` ni en `cli_agents::conversation`.
- **Desventajas:**
  - Atenea no es un agente conversacional por turno ni habla `stream-json`/ACP: es un orquestador de despacho (`atenea_ficha` → `atenea_enrutar` → `atenea_lanzar` → `atenea_worker_start` → sesión Orca aislada por worktree + `OWNS` + revisión ciega).
  - `AgentAdapter::args` espera construir argumentos para un único proceso por turno con `McpCommand` y un stream de `AgentEvent` (`TextDelta`, `ToolStarted`, `TurnDone`). Envolver `atenea lanzar` dentro de `AgentAdapter` obligaría a simular eventos de turno, perdería el control de recibos (`ficha.recibo.json`, `enrutar.recibo.json`, `t3.json`) y ocultaría la separación entre el worker ejecutor y el revisor ciego.
  - Los timeouts y reanudaciones (`--resume`) de `CliConversation` no corresponden al ciclo de vida de una ficha/goal de Orca.

### Opción B: Delegar el paso Build a `atenea lanzar`

Integrar Atenea en el nivel de orquestación de `Rebuild` (`crates/ai/src/rebuild/mod.rs`) como un backend de despacho de Build, manteniendo **Study**, **Check** y **Refine** en Janos:

1. **Preparación de ficha en Build:** Janos materializa el contexto de Build (SPEC, hallazgos de Study, `extra_mcp` incluyendo `craft-anything` y Clío, rutas `OWNS` del proyecto y `close_check`) en una ficha consumible por `atenea_ficha` / `atenea_enrutar`.
2. **Despacho:** Janos invoca `atenea lanzar <ID> --parent <task_id>` (desde `~/projects/delfos/tools/atenea_lanzar.py`), que valida los recibos previos y lanza el worker vía `atenea_worker_start` en su worktree con el modelo/cuota elegidos por Atenea.
3. **Cierre y retorno a Check:** Al recibir `worker_done` (y, si aplica, el dictamen de revisión ciega e integración en la rama destino del proyecto), Janos retoma el ciclo pasando directamente a **Check** sobre el código integrado.
4. **Refinamiento:** Si Check detecta brechas, **Refine** abre una nueva iteración/ficha acotada en lugar de reanudar un hilo ad hoc.

- **Ventajas:**
  - Respeta íntegramente el modelo de gobierno de Atenea (recibos T3, cuotas, aislamiento por worktree/OWNS, revisión ciega).
  - Evita duplicar lógica de enrutamiento de modelos o cuotas dentro de `crates/ai/src/cli_agents/`.
  - Mantiene intactos los adaptadores `AgentAdapter` para ejecución directa (cuando no se delega a Atenea).
- **Desventajas:**
  - Requiere un punto de extensión explícito en `Rebuild` (por ejemplo, un modo/estrategia de Build delegada) además de una convención de intercambio entre `craft.json`/workspace y las fichas de Atenea.

## Recomendación

**Adoptar la Opción B (delegación del paso Build a `atenea lanzar`).**

Motivo: `atenea lanzar` ya resuelve selección de modelo/cuota, aislamiento en worktree, trazabilidad por recibos y verificación independiente; forzar ese flujo dentro de `AgentAdapter` acoplaría un orquestador completo a la interfaz de un subproceso CLI de turno único. La Opción B mantiene `AgentAdapter` limpio para builders directos (candidato a upstream) y acota la integración de Atenea a una capa de delegación propia del fork en `Rebuild`.
