use crate::process::ProcessControlBlock;
use crate::schedulers::Scheduler;

pub struct FcfsScheduler;

impl Scheduler for FcfsScheduler {
    fn name(&self) -> &'static str {
        "fcfs"
    }

    fn select(
        &mut self,
        ready: &[usize],
        _processes: &[ProcessControlBlock],
        current: Option<usize>,
        _time: u32,
    ) -> Option<usize> {
        current.or_else(|| ready.first().copied())
    }
}
