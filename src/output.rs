use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::metrics::Metrics;

pub fn print_single_run_table(result: &Metrics) {
    println!("Scheduler                 {}", result.scheduler);
    println!("Total time                {}", result.total_simulation_time);
    println!(
        "Average waiting time      {:.2}",
        result.average_waiting_time
    );
    println!(
        "Average turnaround time   {:.2}",
        result.average_turnaround_time
    );
    println!(
        "Average response time     {:.2}",
        result.average_response_time
    );
    println!("Throughput                {:.4}", result.throughput);
    println!("CPU utilization           {:.2}%", result.cpu_utilization);
    println!("Context switches          {}", result.context_switch_count);
    println!("Starvation count          {}", result.starvation_count);
}

pub fn print_benchmark_table(results: &[Metrics]) {
    println!(
        "{:<16} {:>8} {:>10} {:>10} {:>10} {:>10} {:>8} {:>8}",
        "scheduler", "time", "wait", "turn", "resp", "cpu%", "cs", "starve"
    );
    for result in results {
        println!(
            "{:<16} {:>8} {:>10.2} {:>10.2} {:>10.2} {:>10.2} {:>8} {:>8}",
            result.scheduler,
            result.total_simulation_time,
            result.average_waiting_time,
            result.average_turnaround_time,
            result.average_response_time,
            result.cpu_utilization,
            result.context_switch_count,
            result.starvation_count
        );
    }
}

pub fn write_benchmark_outputs(out: PathBuf, results: &[Metrics]) -> Result<()> {
    fs::create_dir_all(&out)
        .with_context(|| format!("failed to create output directory {}", out.display()))?;

    let json_path = out.join("benchmark.json");
    let json = serde_json::to_string_pretty(results)?;
    fs::write(&json_path, json)
        .with_context(|| format!("failed to write {}", json_path.display()))?;

    let csv_path = out.join("benchmark.csv");
    let mut writer = csv::Writer::from_path(&csv_path)
        .with_context(|| format!("failed to write {}", csv_path.display()))?;
    for result in results {
        writer.serialize(result)?;
    }
    writer.flush()?;
    Ok(())
}
