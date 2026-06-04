use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

use crate::process::ProcessControlBlock;

pub mod fcfs;
pub mod mlfq;
pub mod priority;
pub mod priority_aging;
pub mod round_robin;
pub mod sjf;
pub mod srtf;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SchedulerKind {
    Fcfs,
    Sjf,
    Srtf,
    Rr,
    Priority,
    PriorityAging,
    Mlfq,
}

impl SchedulerKind {
    pub fn parse(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "fcfs" => Ok(Self::Fcfs),
            "sjf" => Ok(Self::Sjf),
            "srtf" => Ok(Self::Srtf),
            "rr" | "round-robin" | "round_robin" => Ok(Self::Rr),
            "priority" => Ok(Self::Priority),
            "priority-aging" | "priority_aging" => Ok(Self::PriorityAging),
            "mlfq" => Ok(Self::Mlfq),
            other => bail!("unknown scheduler '{}'", other),
        }
    }

    pub fn parse_list(value: &str) -> Result<Vec<Self>> {
        value.split(',').map(Self::parse).collect()
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Fcfs => "fcfs",
            Self::Sjf => "sjf",
            Self::Srtf => "srtf",
            Self::Rr => "rr",
            Self::Priority => "priority",
            Self::PriorityAging => "priority-aging",
            Self::Mlfq => "mlfq",
        }
    }

    pub fn build(self, quantum: u32) -> Box<dyn Scheduler> {
        match self {
            Self::Fcfs => Box::new(fcfs::FcfsScheduler),
            Self::Sjf => Box::new(sjf::SjfScheduler),
            Self::Srtf => Box::new(srtf::SrtfScheduler),
            Self::Rr => Box::new(round_robin::RoundRobinScheduler::new(quantum)),
            Self::Priority => Box::new(priority::PriorityScheduler),
            Self::PriorityAging => Box::new(priority_aging::PriorityAgingScheduler::new(5)),
            Self::Mlfq => Box::new(mlfq::MlfqScheduler::new(vec![2, 4, 8], 25)),
        }
    }
}

pub trait Scheduler {
    fn name(&self) -> &'static str;

    fn select(
        &mut self,
        ready: &[usize],
        processes: &[ProcessControlBlock],
        current: Option<usize>,
        time: u32,
    ) -> Option<usize>;

    fn on_dispatch(&mut self, _pid: usize, _processes: &mut [ProcessControlBlock], _time: u32) {}

    fn on_cpu_tick(&mut self, _pid: usize, _processes: &mut [ProcessControlBlock], _time: u32) {}

    fn on_wait_tick(&mut self, _processes: &mut [ProcessControlBlock], _time: u32) {}

    fn on_preempted(&mut self, _pid: usize, _processes: &mut [ProcessControlBlock], _time: u32) {}

    fn on_blocked_or_completed(
        &mut self,
        _pid: usize,
        _processes: &mut [ProcessControlBlock],
        _time: u32,
    ) {
    }
}

pub fn tie_break(
    processes: &[ProcessControlBlock],
    left: usize,
    right: usize,
) -> std::cmp::Ordering {
    processes[left]
        .arrival_time()
        .cmp(&processes[right].arrival_time())
        .then_with(|| processes[left].pid().cmp(&processes[right].pid()))
}
