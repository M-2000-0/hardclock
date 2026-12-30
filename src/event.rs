use std::cmp::Ordering;
use crate::clock::Time;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event<P> {
    pub time: Time,
    pub seq: u64,
    pub payload: P,
}

impl<P> Event<P> {
    pub fn new(time: Time, seq: u64, payload: P) -> Self {
        Self { time, seq, payload }
    }
}

// Order by (time, seq) for min-heap usage via Reverse wrapper.
impl<P: Eq> Ord for Event<P> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.time.cmp(&other.time).then(self.seq.cmp(&other.seq))
    }
}
impl<P: Eq> PartialOrd for Event<P> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
