use crate::process::ProcessControlBlock;
use crate::schedulers::{tie_break, Scheduler};

pub struct SjfScheduler;

impl Scheduler for SjfScheduler {
    fn name(&self) -> &'static str {
        "sjf"
    }

    fn select(
        &mut self,
        ready: &[usize],
        processes: &[ProcessControlBlock],
        current: Option<usize>,
        _time: u32,
    ) -> Option<usize> {
        current.or_else(|| {
            ready.iter().copied().min_by(|&left, &right| {
                processes[left]
                    .next_cpu_burst_duration()
                    .cmp(&processes[right].next_cpu_burst_duration())
                    .then_with(|| tie_break(processes, left, right))
            })
        })
    }
}
