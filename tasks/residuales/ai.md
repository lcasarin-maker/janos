# Residuales: ai

Líneas comprobadas en `1da97c81`.

- P2: los precios negativos evaden la reserva (`crates/ai/src/rebuild/ledger.rs:116-121`, `crates/ai/src/rebuild/ledger.rs:301`, `crates/ai/src/config.rs:324-333`).
- P2: una de las dos construcciones de `CliSpec` omite `key` (`crates/ai/src/rebuild/question.rs:149-157`; la otra la pasa en `:131`).
- P2: la contabilidad queda parcial si `hold` aborta (`crates/ai/src/agent.rs:930-942`).
- P2: `program_in` cae al PATH si falta el comando explícito (`crates/ai/src/cli_agents/mod.rs:130-138`).
- P3: la salida Debug de `Spend` muestra `-0.0` en las reservas vacías (`crates/ai/src/rebuild/ledger.rs:191`, `crates/ai/src/rebuild/ledger.rs:302`).
- P3: `SpendGate::new_turn()` conserva `refused` (`crates/ai/src/rebuild/ledger.rs:339-343`).
- P3: hay código sin consumidores (`crates/ai/src/billing.rs:135-187`).
