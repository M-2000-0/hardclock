use std::collections::BinaryHeap;
use std::cmp::Reverse;

use crate::clock::{Clock, Time};
use crate::event::Event;
use crate::rng::Rng;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEntry<P> {
    pub time: u64,
    pub seq: u64,
    pub payload: P,
}

#[derive(Debug, Clone)]
pub struct FaultConfig {
    pub drop_chance: f64,
    pub max_delay: u64,
}

impl Default for FaultConfig {
    fn default() -> Self {
        Self { drop_chance: 0.0, max_delay: 0 }
    }
}

pub struct Sim<P: Eq + Clone + std::fmt::Debug> {
    clock: Clock,
    queue: BinaryHeap<Reverse<Event<P>>>,
    next_seq: u64,
    tape: Vec<TraceEntry<P>>,
    pub faults: FaultConfig,
    pub rng: Rng,
    dropped: u64,
}

impl<P: Eq + Clone + std::fmt::Debug> Sim<P> {
    pub fn new(seed: u64) -> Self {
        Self {
            clock: Clock::new(),
            queue: BinaryHeap::new(),
            next_seq: 0,
            tape: Vec::new(),
            faults: FaultConfig::default(),
            rng: Rng::new(seed),
            dropped: 0,
        }
    }

    pub fn now(&self) -> Time { self.clock.now() }
    pub fn is_empty(&self) -> bool { self.queue.is_empty() }
    pub fn len(&self) -> usize { self.queue.len() }
    pub fn dropped(&self) -> u64 { self.dropped }
    pub fn tape(&self) -> &[TraceEntry<P>] { &self.tape }

    pub fn schedule(&mut self, time: Time, payload: P) -> Option<u64> {
        if time.0 < self.clock.now().0 {
            panic!("cannot schedule in the past: now={} at={}", self.clock.now().0, time.0);
        }
        // fault: drop
        if self.faults.drop_chance > 0.0 && self.rng.chance(self.faults.drop_chance) {
            self.dropped += 1;
            return None;
        }
        // fault: delay
        let mut t = time.0;
        if self.faults.max_delay > 0 {
            t += self.rng.range_u64(0, self.faults.max_delay + 1);
        }
        let seq = self.next_seq;
        self.next_seq += 1;
        self.queue.push(Reverse(Event::new(Time(t), seq, payload)));
        Some(seq)
    }

    pub fn schedule_after(&mut self, delay: u64, payload: P) -> Option<u64> {
        let t = Time(self.clock.now().0 + delay);
        self.schedule(t, payload)
    }

    /// Advance clock to next event and return it. Returns None when empty.
    pub fn next(&mut self) -> Option<Event<P>> {
        let Reverse(ev) = self.queue.pop()?;
        self.clock.advance_to(ev.time);
        self.tape.push(TraceEntry { time: ev.time.0, seq: ev.seq, payload: ev.payload.clone() });
        Some(ev)
    }

    /// Run until queue is empty, calling handler for each event.
    /// Handler may schedule new events via &mut Sim.
    pub fn run<F>(&mut self, mut handler: F)
    where
        F: FnMut(Event<P>, &mut Sim<P>),
    {
        while let Some(ev) = self.next() {
            handler(ev, self);
        }
    }

    pub fn trace_hash(&self) -> u64 {
        // FNV-1a over (time, seq, payload debug) for determinism checks.
        let mut h: u64 = 0xcbf29ce484222325;
        for e in &self.tape {
            for b in e.time.to_le_bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
            for b in e.seq.to_le_bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
            let dbg = format!("{:?}", e.payload);
            for b in dbg.as_bytes() { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); }
        }
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::Time;

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum M { A, B, C(u64) }

    #[test]
    fn ordering_by_time_then_seq() {
        let mut sim: Sim<M> = Sim::new(1);
        sim.schedule(Time(10), M::A).unwrap();
        sim.schedule(Time(5), M::B).unwrap();
        sim.schedule(Time(10), M::C(1)).unwrap(); // same time as A but later seq
        let e1 = sim.next().unwrap();
        let e2 = sim.next().unwrap();
        let e3 = sim.next().unwrap();
        assert_eq!(e1.payload, M::B);
        assert_eq!(e1.time, Time(5));
        assert_eq!(e2.payload, M::A); // earlier seq
        assert_eq!(e3.payload, M::C(1));
    }

    #[test]
    fn deterministic_same_seed_same_trace() {
        let run = |seed: u64| {
            let mut sim: Sim<M> = Sim::new(seed);
            sim.schedule(Time(1), M::A).unwrap();
            sim.schedule(Time(3), M::B).unwrap();
            sim.schedule(Time(2), M::C(9)).unwrap();
            sim.run(|ev, sim| {
                if ev.payload == M::A {
                    sim.schedule_after(2, M::C(ev.time.0)).unwrap();
                }
            });
            (sim.tape().to_vec(), sim.trace_hash())
        };
        let a = run(42);
        let b = run(42);
        assert_eq!(a, b);
    }

    #[test]
    fn different_schedule_changes_trace() {
        let mut a: Sim<M> = Sim::new(1);
        a.schedule(Time(1), M::A).unwrap();
        a.run(|_, _| {});
        let mut b: Sim<M> = Sim::new(1);
        b.schedule(Time(2), M::A).unwrap();
        b.run(|_, _| {});
        assert_ne!(a.trace_hash(), b.trace_hash());
    }

    #[test]
    #[should_panic(expected = "cannot schedule in the past")]
    fn cannot_schedule_in_past() {
        let mut sim: Sim<M> = Sim::new(1);
        sim.schedule(Time(10), M::A).unwrap();
        sim.next();
        sim.schedule(Time(5), M::B).unwrap();
    }

    #[test]
    fn fault_injection_is_deterministic() {
        let run = |seed: u64| {
            let mut sim: Sim<M> = Sim::new(seed);
            sim.faults = FaultConfig { drop_chance: 0.3, max_delay: 5 };
            for i in 0..50 { sim.schedule(Time(i), M::C(i)); }
            sim.run(|_, _| {});
            (sim.tape().to_vec(), sim.dropped(), sim.trace_hash())
        };
        assert_eq!(run(99), run(99));
    }
}

    #[test]
    fn fuzz_random_scenario_deterministic() {
        let run = |seed: u64| {
            let mut sim: Sim<M> = Sim::new(seed);
            let mut rng = crate::rng::Rng::new(seed ^ 0x55AA);
            for i in 0..500u64 {
                let t = rng.range_u64(0, 200);
                let payload = M::C(rng.range_u64(0, 10));
                let _ = sim.schedule(Time(t), payload);
                if i % 20 == 0 { while sim.next().is_some() {} } // drain sometimes
            }
            sim.run(|ev, sim| {
                if ev.time.0 % 3 == 0 {
                    let _ = sim.schedule_after(1, M::C(ev.seq));
                }
            });
            (sim.trace_hash(), sim.tape().len())
        };
        assert_eq!(run(7), run(7));
        assert_eq!(run(999), run(999));
    }
