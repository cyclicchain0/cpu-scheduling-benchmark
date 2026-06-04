use anyhow::{bail, Result};

use crate::metrics::{compute_metrics, Metrics};
use crate::process::{BurstKind, ProcessControlBlock, ProcessState};
use crate::schedulers::Scheduler;
use crate::workload::Workload;

#[derive(Clone, Debug)]
pub struct SimulationConfig {
    pub context_switch_cost: u32,
    pub starvation_threshold: u32,
}

pub struct Simulator {
    workload_name: String,
    processes: Vec<ProcessControlBlock>,
    scheduler: Box<dyn Scheduler>,
    config: SimulationConfig,
    time: u32,
    ready: Vec<usize>,
    current: Option<usize>,
    pending_dispatch: Option<usize>,
    context_switch_remaining: u32,
    last_dispatched: Option<usize>,
    busy_time: u32,
    context_switch_count: u32,
}

impl Simulator {
    pub fn new(
        workload: &Workload,
        scheduler: Box<dyn Scheduler>,
        config: SimulationConfig,
    ) -> Result<Self> {
        workload.validate()?;
        let processes = workload
            .processes
            .iter()
            .cloned()
            .map(ProcessControlBlock::new)
            .collect();

        Ok(Self {
            workload_name: workload.name.clone(),
            processes,
            scheduler,
            config,
            time: 0,
            ready: Vec::new(),
            current: None,
            pending_dispatch: None,
            context_switch_remaining: 0,
            last_dispatched: None,
            busy_time: 0,
            context_switch_count: 0,
        })
    }

    pub fn run(mut self) -> Metrics {
        while !self.is_complete() {
            self.admit_arrivals();
            self.unblock_ready_processes();

            if self.context_switch_remaining > 0 {
                self.consume_context_switch_tick();
                continue;
            }

            self.apply_scheduler_decision();

            if self.context_switch_remaining > 0 {
                self.consume_context_switch_tick();
                continue;
            }

            self.update_ready_waiting();
            if let Some(pid) = self.current {
                self.execute_cpu_tick(pid);
            } else {
                self.time += 1;
            }
        }

        compute_metrics(
            self.scheduler.name().to_string(),
            self.workload_name,
            &self.processes,
            self.time,
            self.busy_time,
            self.context_switch_count,
            self.config.starvation_threshold,
        )
    }

    pub fn process_snapshot(&self) -> &[ProcessControlBlock] {
        &self.processes
    }

    fn is_complete(&self) -> bool {
        self.processes
            .iter()
            .all(|process| process.state == ProcessState::Completed)
    }

    fn admit_arrivals(&mut self) {
        for pid in 0..self.processes.len() {
            if self.processes[pid].state == ProcessState::New
                && self.processes[pid].arrival_time() <= self.time
            {
                self.mark_ready(pid);
            }
        }
    }

    fn unblock_ready_processes(&mut self) {
        for pid in 0..self.processes.len() {
            if self.processes[pid].state == ProcessState::Blocked
                && self.processes[pid]
                    .blocked_until
                    .is_some_and(|until| until <= self.time)
            {
                self.processes[pid].blocked_until = None;
                self.mark_ready(pid);
            }
        }
    }

    fn mark_ready(&mut self, pid: usize) {
        if self.processes[pid].current_burst_kind() == Some(&BurstKind::Cpu) {
            self.processes[pid].state = ProcessState::Ready;
            self.processes[pid].ready_since = Some(self.time);
            if !self.ready.contains(&pid) {
                self.ready.push(pid);
            }
        }
    }

    fn update_ready_waiting(&mut self) {
        for &pid in &self.ready {
            let process = &mut self.processes[pid];
            if process.state == ProcessState::Ready {
                process.waiting_time += 1;
                if let Some(ready_since) = process.ready_since {
                    process.max_ready_wait = process
                        .max_ready_wait
                        .max(self.time.saturating_sub(ready_since) + 1);
                }
            }
        }
        self.scheduler.on_wait_tick(&mut self.processes, self.time);
    }

    fn consume_context_switch_tick(&mut self) {
        self.update_ready_waiting();
        self.time += 1;
        self.context_switch_remaining -= 1;
        if self.context_switch_remaining == 0 {
            if let Some(pid) = self.pending_dispatch.take() {
                self.dispatch(pid);
            }
        }
    }

    fn apply_scheduler_decision(&mut self) {
        let decision = self
            .scheduler
            .select(&self.ready, &self.processes, self.current, self.time);

        match (self.current, decision) {
            (Some(active), Some(next)) if active != next => {
                self.processes[active].state = ProcessState::Ready;
                self.processes[active].ready_since = Some(self.time);
                self.ready.push(active);
                self.scheduler
                    .on_preempted(active, &mut self.processes, self.time);
                self.remove_from_ready(next);
                self.start_dispatch(next);
            }
            (None, Some(next)) => {
                self.remove_from_ready(next);
                self.start_dispatch(next);
            }
            _ => {}
        }
    }

    fn start_dispatch(&mut self, pid: usize) {
        let is_switch = self.last_dispatched.is_some_and(|last| last != pid);
        if is_switch {
            self.context_switch_count += 1;
        }

        if is_switch && self.config.context_switch_cost > 0 {
            self.current = None;
            self.pending_dispatch = Some(pid);
            self.context_switch_remaining = self.config.context_switch_cost;
        } else {
            self.dispatch(pid);
        }
    }

    fn dispatch(&mut self, pid: usize) {
        self.processes[pid].state = ProcessState::Running;
        self.processes[pid].ready_since = None;
        self.processes[pid]
            .first_started_at
            .get_or_insert(self.time);
        self.current = Some(pid);
        self.last_dispatched = Some(pid);
        self.scheduler
            .on_dispatch(pid, &mut self.processes, self.time);
    }

    fn execute_cpu_tick(&mut self, pid: usize) {
        self.busy_time += 1;
        self.processes[pid].remaining_in_burst -= 1;
        self.scheduler
            .on_cpu_tick(pid, &mut self.processes, self.time);
        self.time += 1;

        if self.processes[pid].remaining_in_burst == 0 {
            self.finish_cpu_burst(pid);
        }
    }

    fn finish_cpu_burst(&mut self, pid: usize) {
        self.current = None;
        self.processes[pid].burst_index += 1;

        let next_burst = self.processes[pid]
            .spec
            .bursts
            .get(self.processes[pid].burst_index)
            .cloned();

        match next_burst {
            Some(burst) if burst.kind == BurstKind::Io => {
                let unblock_at = self.time + burst.duration;
                self.processes[pid].burst_index += 1;
                let next_cpu_duration = self.processes[pid]
                    .spec
                    .bursts
                    .get(self.processes[pid].burst_index)
                    .map(|next| next.duration);
                if let Some(duration) = next_cpu_duration {
                    self.processes[pid].remaining_in_burst = duration;
                    self.processes[pid].state = ProcessState::Blocked;
                    self.processes[pid].blocked_until = Some(unblock_at);
                } else {
                    self.complete_process(pid);
                }
            }
            Some(burst) if burst.kind == BurstKind::Cpu => {
                self.processes[pid].remaining_in_burst = burst.duration;
                self.mark_ready(pid);
            }
            Some(_) => unreachable!("I/O bursts are handled when a CPU burst completes"),
            None => self.complete_process(pid),
        }

        self.scheduler
            .on_blocked_or_completed(pid, &mut self.processes, self.time);
    }

    fn complete_process(&mut self, pid: usize) {
        self.processes[pid].state = ProcessState::Completed;
        self.processes[pid].completed_at = Some(self.time);
        self.processes[pid].ready_since = None;
        self.processes[pid].blocked_until = None;
    }

    fn remove_from_ready(&mut self, pid: usize) {
        if let Some(position) = self.ready.iter().position(|&candidate| candidate == pid) {
            self.ready.remove(position);
        }
    }
}

pub fn validate_scheduler_inputs(quantum: u32, context_switch_cost: u32) -> Result<()> {
    if quantum == 0 {
        bail!("quantum must be greater than zero");
    }
    if context_switch_cost > 10_000 {
        bail!("context switch cost is unrealistically large");
    }
    Ok(())
}
