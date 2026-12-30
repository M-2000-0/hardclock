# hardclock spec (v1)

## Model
- **Time** is a discrete u64 tick controlled by the simulator (no wall clock).
- **Events** are `(time, seq, payload)`.
- **Ordering is total:** `(time ASC, seq ASC)`. Sequence breaks ties deterministically.
- **Clock invariant:** the clock never moves backward. Scheduling in the past panics.
- **Tape:** every executed event is recorded as a trace entry in execution order.

## Operations
- `schedule(time, payload)` — enqueue an event at an absolute time.
- `schedule_after(delay, payload)` — enqueue relative to current clock.
- `next()` — pop next event, advance clock to its time, record it on the tape.
- `run(handler)` — execute until queue is empty; handler may schedule new events.

## Fault injection (v1)
- `drop_chance` — probabilistically drop scheduled events (counted).
- `max_delay` — add deterministic random delay `[0, max_delay]` to scheduled time.
Faults use the simulator RNG, so the same seed + config => same fault behavior.

## Determinism guarantee
Given the same initial scenario, seed, and fault config, hardclock produces the same trace (same ordered events) and the same trace hash.

## Limits (v1)
- Single-threaded, in-memory.
- No persistence beyond CSV tape export.
- Trace hash includes time/seq/payload debug; not a cryptographic commitment.
- Faults are simple (drop/delay), not full network partitions/reorderings.
