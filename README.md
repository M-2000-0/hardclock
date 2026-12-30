# hardclock

Deterministic in-memory event simulator/replay harness (Rust, std-only): a simulated clock + total-order event queue + execution tape.

## Scope / invariant
- **Scope:** library + CLI for scheduling/executing events at simulated time, recording an execution tape, and reproducing runs under the same scenario/seed/fault config.
- **Core invariant (code/tests):** event execution order is total by `(time, seq)`; the clock does not move backward; for the same seed/scenario/fault config, the tape/trace hash is deterministic (`src/sim.rs` tests).

## Assumes / Guarantees / Non-Goals

| Category | Statement | Grounding |
|---|---|---|
| Assumes | Time is discrete `u64` ticks (`Time(pub u64)`). | `src/clock.rs` |
| Assumes | Event payloads are `Eq + Clone + Debug` (Debug used in trace hash). | `src/sim.rs` |
| Assumes | Faults (if enabled) are driven by the simulator RNG; same seed/config => same fault decisions. | `src/sim.rs`, `src/rng.rs` |
| Guarantees | Next event is selected by `(time ASC, seq ASC)`. | `ordering_by_time_then_seq` (`src/sim.rs`) |
| Guarantees | Same seed/scenario produces same tape and trace hash. | `deterministic_same_seed_same_trace` (`src/sim.rs`) |
| Guarantees | Different schedule changes trace hash (smoke). | `different_schedule_changes_trace` (`src/sim.rs`) |
| Guarantees | Scheduling in the past panics. | `cannot_schedule_in_past` (`src/sim.rs`) |
| Guarantees | Fault injection (drop/delay) is deterministic for same seed/config. | `fault_injection_is_deterministic` (`src/sim.rs`) |
| Guarantees | Randomized scenario (scheduling + interleaved drain/run) is deterministic for same seed. | `fuzz_random_scenario_deterministic` (`src/sim.rs`) |
| Guarantees | Empty run is deterministic. | `empty_run_is_deterministic` (`src/sim.rs`) |
| Guarantees | Tape is ordered by `(time, seq)` in the tested randomized scenario. | `tape_is_always_time_seq_ordered` (`src/sim.rs`) |
| Non-Goal | No wall-clock/timezone/DST handling; this is a simulated tick clock. | `src/clock.rs` |
| Non-Goal | No distributed consensus/network partition model; fault model is drop/delay only. | `src/sim.rs` (`FaultConfig`) |
| Non-Goal | No tape import/replay-from-file runner in CLI (CSV/JSONL export exists). | `src/tape.rs`, `src/main.rs` |
| Non-Goal | Trace hash is not a cryptographic commitment. | `trace_hash` uses FNV-1a-style mixing (`src/sim.rs`) |

## Verification (exact commands)

```powershell
cargo test --all
cargo run -- --seed 42
cargo run -- --seed 42 --fault-drop 0.2 --fault-delay 5 --export trace.csv
cargo run -- --bench
```

CI (GitHub Actions, `.github/workflows/ci.yml`): runs on `push`/`pull_request` on `ubuntu-latest` with stable Rust and executes:
```sh
cargo test --all
cargo run -- --seed 42
```

## CLI (from `src/main.rs`)
- `--seed <u64>` (default `42`)
- `--fault-drop <f64>` (default `0.0`)
- `--fault-delay <u64>` (default `0`)
- `--export <path.csv>`
- `--export-jsonl <path.jsonl>`
- `--bench`

Default mode runs the built-in request/retry/timeout demo twice, prints trace/hash, runs a fault-injection determinism demo, and optionally exports the tape.

## Known failure modes / limits
- **Scheduling in the past panics** by design (`schedule` / `Clock::advance_to`).
- **Fault model is limited** to probabilistic drop and bounded random delay; no duplication/reorder-window/partition faults.
- **Payload hashing uses `Debug` formatting** (`trace_hash`); hash is for determinism checks, not security.
- **Single-threaded/in-memory only**; no persistence beyond CSV export.
- **Benchmark output is machine/build dependent**; no throughput number is guaranteed.
- **Large schedules are limited by memory/time** (events stored in a binary heap; tape stores executed entries).

## Maintenance status
- **Status:** active prototype / research artifact (v1).
- **Evidence:** initial implementation and hardening commits present in git history; CI configured for tests + demo run.
- **No stability/SLA guarantee.**

## License
MIT (`LICENSE`, Copyright (c) 2026 Patricio Zambrano).
