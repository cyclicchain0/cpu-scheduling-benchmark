use serde::{Deserialize, Serialize};

use crate::process::{ProcessControlBlock, ProcessState};

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Metrics {
    pub scheduler: String,
    pub workload: String,
    pub average_waiting_time: f64,
    pub average_turnaround_time: f64,
    pub average_response_time: f64,
    pub throughput: f64,
    pub cpu_utilization: f64,
    pub context_switch_count: u32,
    pub starvation_count: u32,
    pub total_simulation_time: u32,
}

pub fn compute_metrics(
    scheduler: String,
    workload: String,
    processes: &[ProcessControlBlock],
    total_time: u32,
    busy_time: u32,
    context_switch_count: u32,
    starvation_threshold: u32,
) -> Metrics {
    let completed: Vec<_> = processes
        .iter()
        .filter(|process| process.state == ProcessState::Completed)
        .collect();
    let count = completed.len().max(1) as f64;

    let waiting_sum: u32 = completed.iter().map(|process| process.waiting_time).sum();
    let turnaround_sum: u32 = completed
        .iter()
        .filter_map(|process| process.turnaround_time())
        .sum();
    let response_sum: u32 = completed
        .iter()
        .filter_map(|process| process.response_time())
        .sum();
    let starvation_count = completed
        .iter()
        .filter(|process| process.max_ready_wait >= starvation_threshold)
        .count() as u32;

    Metrics {
        scheduler,
        workload,
        average_waiting_time: waiting_sum as f64 / count,
        average_turnaround_time: turnaround_sum as f64 / count,
        average_response_time: response_sum as f64 / count,
        throughput: if total_time == 0 {
            0.0
        } else {
            completed.len() as f64 / total_time as f64
        },
        cpu_utilization: if total_time == 0 {
            0.0
        } else {
            busy_time as f64 * 100.0 / total_time as f64
        },
        context_switch_count,
        starvation_count,
        total_simulation_time: total_time,
    }
}
