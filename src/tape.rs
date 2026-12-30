use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use crate::sim::TraceEntry;

pub fn write_trace_csv<P: std::fmt::Debug>(path: &Path, tape: &[TraceEntry<P>]) -> io::Result<()> {
    let mut f = File::create(path)?;
    writeln!(f, "time,seq,payload")?;
    for e in tape {
        let payload = format!("{:?}", e.payload).replace(',', ";");
        writeln!(f, "{},{},{}", e.time, e.seq, payload)?;
    }
    Ok(())
}

pub fn write_trace_jsonl<P: std::fmt::Debug>(path: &Path, tape: &[TraceEntry<P>]) -> io::Result<()> {
    let mut f = File::create(path)?;
    for e in tape {
        let payload = format!("{:?}", e.payload).replace('"', "\\\"");
        writeln!(f, "{{\"time\":{},\"seq\":{},\"payload\":\"{}\"}}", e.time, e.seq, payload)?;
    }
    Ok(())
}
