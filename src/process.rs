use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum BurstKind {
    Cpu,
    Io,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Burst {
    pub kind: BurstKind,
    pub duration: u32,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ProcessSpec {
    pub pid: u32,
    pub arrival_time: u32,
    pub priority: i32,
    pub bursts: Vec<Burst>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProcessState {
    New,
    Ready,
    Running,
    Blocked,
    Completed,
}

#[derive(Clone, Debug)]
pub struct ProcessControlBlock {
    pub spec: ProcessSpec,
    pub state: ProcessState,
    pub burst_index: usize,
    pub remaining_in_burst: u32,
    pub effective_priority: i32,
    pub first_started_at: Option<u32>,
    pub completed_at: Option<u32>,
    pub ready_since: Option<u32>,
    pub waiting_time: u32,
    pub max_ready_wait: u32,
    pub blocked_until: Option<u32>,
    pub mlfq_level: usize,
}

impl ProcessControlBlock {
    pub fn new(spec: ProcessSpec) -> Self {
        let remaining_in_burst = spec.bursts.first().map_or(0, |burst| burst.duration);
        let effective_priority = spec.priority;
        Self {
            spec,
            state: ProcessState::New,
            burst_index: 0,
            remaining_in_burst,
            effective_priority,
            first_started_at: None,
            completed_at: None,
            ready_since: None,
            waiting_time: 0,
            max_ready_wait: 0,
            blocked_until: None,
            mlfq_level: 0,
        }
    }

    pub fn pid(&self) -> u32 {
        self.spec.pid
    }

    pub fn arrival_time(&self) -> u32 {
        self.spec.arrival_time
    }

    pub fn base_priority(&self) -> i32 {
        self.spec.priority
    }

    pub fn current_burst_kind(&self) -> Option<&BurstKind> {
        self.spec
            .bursts
            .get(self.burst_index)
            .map(|burst| &burst.kind)
    }

    pub fn current_cpu_remaining(&self) -> u32 {
        match self.current_burst_kind() {
            Some(BurstKind::Cpu) => self.remaining_in_burst,
            _ => 0,
        }
    }

    pub fn next_cpu_burst_duration(&self) -> u32 {
        self.spec
            .bursts
            .iter()
            .skip(self.burst_index)
            .find(|burst| matches!(&burst.kind, BurstKind::Cpu))
            .map_or(u32::MAX, |burst| burst.duration)
    }

    pub fn turnaround_time(&self) -> Option<u32> {
        self.completed_at
            .map(|completed| completed.saturating_sub(self.arrival_time()))
    }

    pub fn response_time(&self) -> Option<u32> {
        self.first_started_at
            .map(|started| started.saturating_sub(self.arrival_time()))
    }
}
