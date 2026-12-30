# Design Notes

## Why this project
Timing bugs hide in plain sight. hardclock makes "when" explicit: a simulated clock, a totally ordered queue, and a recorded tape. If a scenario fails once, you can replay it exactly.

## Key decisions
- **Discrete tick clock (`u64`)**: simple, deterministic, no wall-clock dependency.
- **Total order `(time, seq)`**: sequence breaks ties so two events at the same tick never race.
- **Min-heap via `BinaryHeap<Reverse<Event<P>>>`**: efficient next-event selection with explicit ordering.
- **Handler-driven run loop**: events can schedule follow-up events; this models retries/timeouts naturally.
- **Tape + hash**: trace is recorded for replay comparison; hash gives a quick determinism check (not cryptographic).
- **Faults are deterministic**: drop/delay use the sim RNG, so faulted runs are reproducible too.

## Guarantees
- Clock never moves backward.
- No past scheduling (panics, surfaces bugs early).
- Same seed + scenario + fault config => identical trace.

## Limits / next work
- Single-threaded; no real concurrency model.
- Fault model is simple (drop/delay) — no partitions/duplication/reorder windows yet.
- No tape file import/replay runner yet (CSV export exists for inspection).
- State snapshotting/checkpoints would make long simulations easier to debug.
