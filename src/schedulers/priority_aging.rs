use crate::process::{ProcessControlBlock, ProcessState};
use crate::schedulers::{tie_break, Scheduler};

pub struct PriorityAgingScheduler {
    aging_interval: u32,
}

impl PriorityAgingScheduler {
    pub fn new(aging_interval: u32) -> Self {
        Self {
            aging_interval: aging_interval.max(1),
        }
    }
}

impl Scheduler for PriorityAgingScheduler {
    fn name(&self) -> &'static str {
        "priority-aging"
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
                .effective_priority
                .cmp(&processes[right].effective_priority)
                .then_with(|| tie_break(processes, left, right))
        });

        match (current, best_ready) {
            (Some(active), Some(candidate))
                if processes[candidate].effective_priority
                    < processes[active].effective_priority =>
            {
                Some(candidate)
            }
            (Some(active), _) => Some(active),
            (None, candidate) => candidate,
        }
    }

    fn on_wait_tick(&mut self, processes: &mut [ProcessControlBlock], _time: u32) {
        for process in processes {
            if process.state == ProcessState::Ready
                && process.waiting_time % self.aging_interval == 0
            {
                process.effective_priority -= 1;
            }
        }
    }

    fn on_dispatch(&mut self, pid: usize, processes: &mut [ProcessControlBlock], _time: u32) {
        processes[pid].effective_priority = processes[pid].base_priority();
    }
}
