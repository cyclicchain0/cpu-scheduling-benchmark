use crate::process::{ProcessControlBlock, ProcessState};
use crate::schedulers::{tie_break, Scheduler};

pub struct MlfqScheduler {
    quantums: Vec<u32>,
    boost_interval: u32,
    elapsed: u32,
}

impl MlfqScheduler {
    pub fn new(quantums: Vec<u32>, boost_interval: u32) -> Self {
        Self {
            quantums: if quantums.is_empty() {
                vec![2, 4, 8]
            } else {
                quantums
            },
            boost_interval: boost_interval.max(1),
            elapsed: 0,
        }
    }

    fn quantum_for(&self, level: usize) -> u32 {
        self.quantums.get(level).copied().unwrap_or(8)
    }

    fn boost_ready_and_running(&mut self, processes: &mut [ProcessControlBlock], time: u32) {
        if time > 0 && time.is_multiple_of(self.boost_interval) {
            for process in processes {
                if matches!(process.state, ProcessState::Ready | ProcessState::Running) {
                    process.mlfq_level = 0;
                }
            }
            self.elapsed = 0;
        }
    }
}

impl Scheduler for MlfqScheduler {
    fn name(&self) -> &'static str {
        "mlfq"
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
                .mlfq_level
                .cmp(&processes[right].mlfq_level)
                .then_with(|| tie_break(processes, left, right))
        });

        match (current, best_ready) {
            (Some(active), Some(candidate))
                if processes[candidate].mlfq_level < processes[active].mlfq_level =>
            {
                Some(candidate)
            }
            (Some(active), Some(candidate))
                if self.elapsed >= self.quantum_for(processes[active].mlfq_level) =>
            {
                Some(candidate)
            }
            (Some(active), _) => Some(active),
            (None, candidate) => candidate,
        }
    }

    fn on_dispatch(&mut self, _pid: usize, processes: &mut [ProcessControlBlock], time: u32) {
        self.boost_ready_and_running(processes, time);
        self.elapsed = 0;
    }

    fn on_cpu_tick(&mut self, _pid: usize, _processes: &mut [ProcessControlBlock], _time: u32) {
        self.elapsed += 1;
    }

    fn on_wait_tick(&mut self, processes: &mut [ProcessControlBlock], time: u32) {
        self.boost_ready_and_running(processes, time);
    }

    fn on_preempted(&mut self, pid: usize, processes: &mut [ProcessControlBlock], _time: u32) {
        if self.elapsed >= self.quantum_for(processes[pid].mlfq_level) {
            processes[pid].mlfq_level =
                (processes[pid].mlfq_level + 1).min(self.quantums.len() - 1);
        }
        self.elapsed = 0;
    }

    fn on_blocked_or_completed(
        &mut self,
        pid: usize,
        processes: &mut [ProcessControlBlock],
        _time: u32,
    ) {
        processes[pid].mlfq_level = processes[pid].mlfq_level.saturating_sub(1);
        self.elapsed = 0;
    }
}
