use anyhow::Result;
use clap::Parser;
use cpu_scheduling_benchmark::benchmark::{benchmark_schedulers, run_scheduler};
use cpu_scheduling_benchmark::cli::{Cli, Command};
use cpu_scheduling_benchmark::output::{
    print_benchmark_table, print_single_run_table, write_benchmark_outputs,
};
use cpu_scheduling_benchmark::schedulers::SchedulerKind;
use cpu_scheduling_benchmark::workload::{generate_workload, load_workload, save_workload};

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Run {
            scheduler,
            workload,
            quantum,
            context_switch_cost,
            starvation_threshold,
        } => {
            let workload = load_workload(workload)?;
            let scheduler = SchedulerKind::parse(&scheduler)?;
            let result = run_scheduler(
                &workload,
                scheduler,
                quantum,
                context_switch_cost,
                starvation_threshold,
            )?;
            print_single_run_table(&result);
        }
        Command::Benchmark {
            workload,
            schedulers,
            quantum,
            context_switch_cost,
            starvation_threshold,
            out,
        } => {
            let workload = load_workload(workload)?;
            let schedulers = SchedulerKind::parse_list(&schedulers)?;
            let results = benchmark_schedulers(
                &workload,
                &schedulers,
                quantum,
                context_switch_cost,
                starvation_threshold,
            )?;
            print_benchmark_table(&results);
            write_benchmark_outputs(out, &results)?;
        }
        Command::Generate {
            profile,
            processes,
            seed,
            out,
        } => {
            let workload = generate_workload(&profile, processes, seed)?;
            save_workload(out, &workload)?;
            println!(
                "Generated workload '{}' with {} processes",
                workload.name,
                workload.processes.len()
            );
        }
    }

    Ok(())
}
