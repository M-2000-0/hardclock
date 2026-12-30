use std::env;
use std::path::PathBuf;
use std::time::Instant;

use hardclock::{FaultConfig, Sim, Time, write_trace_csv, write_trace_jsonl};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Msg {
    Request { id: u64 },
    Retry { id: u64, attempt: u32 },
    Timeout { id: u64 },
    Done { id: u64 },
    Tick { n: u64 },
}

fn parse_arg(name: &str) -> Option<String> {
    let mut it = env::args().skip(1);
    while let Some(a) = it.next() { if a == name { return it.next(); } }
    None
}
fn has_flag(name: &str) -> bool { env::args().any(|a| a == name) }

fn main() {
    let seed: u64 = parse_arg("--seed").and_then(|v| v.parse().ok()).unwrap_or(42);
    let drop: f64 = parse_arg("--fault-drop").and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let delay: u64 = parse_arg("--fault-delay").and_then(|v| v.parse().ok()).unwrap_or(0);
    let export: Option<PathBuf> = parse_arg("--export").map(PathBuf::from);
    let export_jsonl: Option<PathBuf> = parse_arg("--export-jsonl").map(PathBuf::from);
    if has_flag("--bench") { bench(); return; }

    println!("hardclock — deterministic event simulator & replay harness\n");

    let trace1 = run_scenario(seed, drop, delay);
    let trace2 = run_scenario(seed, drop, delay);

    println!("run 1: events={} hash={:016x}", trace1.len(), hash_trace(&trace1));
    println!("run 2: events={} hash={:016x}", trace2.len(), hash_trace(&trace2));
    println!("deterministic: {}", trace1 == trace2);

    println!("\n--- trace (first run) ---");
    for e in &trace1 { println!("t={:>4} seq={:>3}  {:?}", e.time, e.seq, e.payload); }
    println!("\nreplay check: {}", if trace1 == trace2 { "PASS (identical trace)" } else { "FAIL" });

    println!("\n=== same-tick ordering demo (tie broken by seq) ===");
    let mut t1: Sim<Msg> = Sim::new(1);
    t1.schedule(Time(10), Msg::Timeout { id: 99 });
    t1.schedule(Time(10), Msg::Retry { id: 99, attempt: 1 });
    t1.schedule(Time(10), Msg::Done { id: 99 });
    t1.run(|_, _| {});
    for e in t1.tape() { println!("t={:>4} seq={:>3}  {:?}", e.time, e.seq, e.payload); }
    println!("deterministic tie-break: (time,seq) ordering is total");

    println!("\n=== fault injection demo (drop=0.2, delay<=3, seed={}) ===", seed);
    let f1 = run_scenario(seed, 0.2, 3);
    let f2 = run_scenario(seed, 0.2, 3);
    println!("fault run 1: events={} hash={:016x}", f1.len(), hash_trace(&f1));
    println!("fault run 2: events={} hash={:016x}", f2.len(), hash_trace(&f2));
    println!("deterministic under faults: {}", f1 == f2);

    if let Some(path) = export {
        match write_trace_csv(&path, &trace1) {
            Ok(_) => println!("\ntape exported: {}", path.display()),
            Err(e) => eprintln!("export failed: {e}"),
        }
    }
    if let Some(path) = export_jsonl {
        match write_trace_jsonl(&path, &trace1) {
            Ok(_) => println!("tape exported (jsonl): {}", path.display()),
            Err(e) => eprintln!("export failed: {e}"),
        }
    }
}

fn run_scenario(seed: u64, drop: f64, delay: u64) -> Vec<hardclock::TraceEntry<Msg>> {
    let mut sim: Sim<Msg> = Sim::new(seed);
    sim.faults = FaultConfig { drop_chance: drop, max_delay: delay };
    for id in 1..=3 { sim.schedule(Time(id * 10), Msg::Request { id }); }
    sim.run(|ev, sim| match ev.payload.clone() {
        Msg::Request { id } => {
            sim.schedule_after(15, Msg::Timeout { id });
            sim.schedule_after(5, Msg::Retry { id, attempt: 1 });
        }
        Msg::Retry { id, attempt } => {
            if attempt < 2 { sim.schedule_after(5, Msg::Retry { id, attempt: attempt + 1 }); }
            else { sim.schedule_after(3, Msg::Done { id }); }
        }
        Msg::Timeout { id: _ } | Msg::Done { id: _ } | Msg::Tick { n: _ } => {}
    });
    sim.tape().to_vec()
}

fn bench() {
    let n: u64 = 500_000;
    let mut sim: Sim<Msg> = Sim::new(1);
    for i in 0..n { sim.schedule(Time(i % 10_000), Msg::Tick { n: i }); }
    let start = Instant::now();
    sim.run(|ev, sim| {
        // reschedule 10% to create dynamic workload
        if ev.seq % 10 == 0 { sim.schedule_after(1, Msg::Tick { n: ev.seq }); }
    });
    let elapsed = start.elapsed();
    let total = sim.tape().len() as f64;
    println!("=== hardclock bench ===");
    println!("events executed: {}", sim.tape().len());
    println!("elapsed: {:.3}s", elapsed.as_secs_f64());
    println!("throughput: {:.0} events/sec", total / elapsed.as_secs_f64());
    println!("trace_hash: {:016x}", sim.trace_hash());
}

fn hash_trace(trace: &[hardclock::TraceEntry<Msg>]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for e in trace {
        for b in e.time.to_le_bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
        for b in e.seq.to_le_bytes() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
        let dbg = format!("{:?}", e.payload);
        for b in dbg.as_bytes() { h ^= *b as u64; h = h.wrapping_mul(0x100000001b3); }
    }
    h
}
