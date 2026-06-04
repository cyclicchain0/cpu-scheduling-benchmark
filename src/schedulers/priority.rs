use crate::process::ProcessControlBlock;
use crate::schedulers::{tie_break, Scheduler};

pub struct PriorityScheduler;

impl Scheduler for PriorityScheduler {
    fn name(&self) -> &'static str {
        "priority"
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
                    .base_priority()
                    .cmp(&processes[right].base_priority())
                    .then_with(|| tie_break(processes, left, right))
            })
        })
    }
}
