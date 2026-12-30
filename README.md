# hardclock

A small, deterministic **event simulator & replay harness** written in Rust (std-only).

`hardclock` runs time-dependent logic against a simulated clock and a totally ordered event queue, records a tape, and makes the same run reproducible. Same seed + same scenario = same trace.

> Built for the bugs that only happen "sometimes": timing, ordering, retries, timeouts.

## What it includes

- **Simulated clock** — controlled time (`u64` ticks), never moves backward.
- **Deterministic event queue** — total order by `(time, seq)`.
- **Schedule / run loop** — handlers execute events and can schedule future events.
- **Tape + replay check** — executed events recorded; trace hash for quick comparison.
- **Fault injection (v1)** — deterministic drop/delay faults driven by the sim RNG.
- **CSV tape export** — inspect runs externally.
- **Benchmark** — events/sec throughput mode.
- **Tests** — ordering, determinism, backward-time panic, deterministic fault injection, randomized-scenario determinism, tape-order invariant.

## Quick start

```powershell
cargo test
cargo run
```

### CLI

```powershell
# deterministic run (includes a fault-injection determinism demo)
cargo run -- --seed 42

# inject faults (deterministic for the same seed)
cargo run -- --seed 42 --fault-drop 0.2 --fault-delay 5

# export tape
cargo run -- --seed 42 --export trace.csv
```

## Example

```text
run 1: events=15 hash=0f9cff45a957e411
run 2: events=15 hash=0f9cff45a957e411
deterministic: true
...
replay check: PASS (identical trace)
```

## Core model

```text
scenario/schedule --> [min-heap by (time, seq) + sim clock] --> handler
                                      |
                                      v
                               tape (trace entries) --> replay/compare
```

## Guarantees

- Total event ordering: `(time, seq)`.
- Clock never moves backward.
- Same seed + same scenario + same fault config => identical trace.
- No wall-clock access in the core.

See [`docs/spec.md`](docs/spec.md).

## Project layout

```text
hardclock/
  src/
    main.rs    # demo scenario (request/retry/timeout) + CLI
    lib.rs
    clock.rs   # simulated clock
    event.rs   # ordered event type
    sim.rs     # scheduler, runner, tape, faults, trace hash
    rng.rs     # deterministic PRNG
    tape.rs    # CSV export
  docs/
    spec.md
  .github/workflows/ci.yml
  LICENSE
```

## Roadmap

- [ ] JSON tape export/import + replay-from-tape mode
- [ ] State snapshots/checkpoints
- [ ] More fault modes (reorder window, duplicate, partition)
- [ ] Property tests over random scenarios
- [ ] Library examples (retry/backoff, timer wheel, job scheduler)

## License

MIT — see [`LICENSE`](LICENSE).
