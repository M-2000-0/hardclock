#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time(pub u64);

#[derive(Debug, Clone)]
pub struct Clock {
    now: Time,
}

impl Clock {
    pub fn new() -> Self {
        Self { now: Time(0) }
    }
    pub fn now(&self) -> Time {
        self.now
    }
    pub fn advance_to(&mut self, t: Time) {
        if t.0 < self.now.0 {
            panic!("clock cannot move backward: now={} target={}", self.now.0, t.0);
        }
        self.now = t;
    }
    pub fn advance_by(&mut self, dt: u64) {
        self.now = Time(self.now.0 + dt);
    }
}

impl Default for Clock {
    fn default() -> Self { Self::new() }
}
