use crate::process::ProcessControlBlock;
use crate::schedulers::Scheduler;

pub struct RoundRobinScheduler {
    quantum: u32,
    elapsed: u32,
}

impl RoundRobinScheduler {
    pub fn new(quantum: u32) -> Self {
        Self {
            quantum: quantum.max(1),
            elapsed: 0,
        }
    }
}

impl Scheduler for RoundRobinScheduler {
    fn name(&self) -> &'static str {
        "rr"
    }

    fn select(
        &mut self,
        ready: &[usize],
        _processes: &[ProcessControlBlock],
        current: Option<usize>,
        _time: u32,
    ) -> Option<usize> {
        if current.is_some() && self.elapsed < self.quantum {
            current
        } else {
            ready.first().copied().or(current)
        }
    }

    fn on_dispatch(&mut self, _pid: usize, _processes: &mut [ProcessControlBlock], _time: u32) {
        self.elapsed = 0;
    }

    fn on_cpu_tick(&mut self, _pid: usize, _processes: &mut [ProcessControlBlock], _time: u32) {
        self.elapsed += 1;
    }

    fn on_preempted(&mut self, _pid: usize, _processes: &mut [ProcessControlBlock], _time: u32) {
        self.elapsed = 0;
    }

    fn on_blocked_or_completed(
        &mut self,
        _pid: usize,
        _processes: &mut [ProcessControlBlock],
        _time: u32,
    ) {
        self.elapsed = 0;
    }
}
