use anyhow::Result;

use crate::metrics::Metrics;
use crate::schedulers::SchedulerKind;
use crate::simulator::{validate_scheduler_inputs, SimulationConfig, Simulator};
use crate::workload::Workload;

pub fn run_scheduler(
    workload: &Workload,
    scheduler: SchedulerKind,
    quantum: u32,
    context_switch_cost: u32,
    starvation_threshold: u32,
) -> Result<Metrics> {
    validate_scheduler_inputs(quantum, context_switch_cost)?;
    let simulator = Simulator::new(
        workload,
        scheduler.build(quantum),
        SimulationConfig {
            context_switch_cost,
            starvation_threshold,
        },
    )?;
    Ok(simulator.run())
}

pub fn benchmark_schedulers(
    workload: &Workload,
    schedulers: &[SchedulerKind],
    quantum: u32,
    context_switch_cost: u32,
    starvation_threshold: u32,
) -> Result<Vec<Metrics>> {
    schedulers
        .iter()
        .copied()
        .map(|scheduler| {
            run_scheduler(
                workload,
                scheduler,
                quantum,
                context_switch_cost,
                starvation_threshold,
            )
        })
        .collect()
}
