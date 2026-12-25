# Residuales: ai

Líneas comprobadas en `1da97c81`.

- P2: los precios negativos evaden la reserva (`crates/ai/src/rebuild/ledger.rs:116-121`, `crates/ai/src/rebuild/ledger.rs:301`, `crates/ai/src/config.rs:324-333`).
- P2: una de las dos construcciones de `CliSpec` omite `key` (`crates/ai/src/rebuild/question.rs:149-157`; la otra la pasa en `:131`).
- P2: la contabilidad queda parcial si `hold` aborta (`crates/ai/src/agent.rs:930-942`).
- P2: `program_in` cae al PATH si falta el comando explícito (`crates/ai/src/cli_agents/mod.rs:130-138`).
- P3: la salida Debug de `Spend` muestra `-0.0` en las reservas vacías (`crates/ai/src/rebuild/ledger.rs:191`, `crates/ai/src/rebuild/ledger.rs:302`).
- P3: `SpendGate::new_turn()` conserva `refused` (`crates/ai/src/rebuild/ledger.rs:339-343`).

Líneas comprobadas en `c7ba46ff`.

- P2: en una construcción cobrada a clave, un extractor en un servidor local que no reporta uso detiene o pregunta aunque no cueste; falla hacia lo seguro (`crates/ai/src/rebuild/mod.rs:1835`).
- P2: con un agente que usa clave como constructor, la estimación de un extractor por API cuenta como cobrada (`crates/ai/src/rebuild/mod.rs:2531-2533`, `crates/ai/src/rebuild/spending.rs:51-62`).
- P3: «Just ask» registra su costo, pero no pasa por `spend_gate` (`crates/ai/src/rebuild/question.rs:169-174`).
