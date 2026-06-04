use crate::process::ProcessControlBlock;
use crate::schedulers::{tie_break, Scheduler};

pub struct SrtfScheduler;

impl Scheduler for SrtfScheduler {
    fn name(&self) -> &'static str {
        "srtf"
    }

    fn select(
        &mut self,
        ready: &[usize],
        processes: &[ProcessControlBlock],
        current: Option<usize>,
        _time: u32,
    ) -> Option<usize> {
        let best_ready = ready.iter().copied().min_by(|&left, &right| {
            processes[left]
                .current_cpu_remaining()
                .cmp(&processes[right].current_cpu_remaining())
                .then_with(|| tie_break(processes, left, right))
        });

        match (current, best_ready) {
            (Some(active), Some(candidate))
                if processes[candidate].current_cpu_remaining()
                    < processes[active].current_cpu_remaining() =>
            {
                Some(candidate)
            }
            (Some(active), _) => Some(active),
            (None, candidate) => candidate,
        }
    }
}
