use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "cpu-scheduling-benchmark")]
#[command(about = "Benchmark discrete-time CPU scheduling algorithms")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    Run {
        #[arg(long)]
        scheduler: String,
        #[arg(long)]
        workload: PathBuf,
        #[arg(long, default_value_t = 4)]
        quantum: u32,
        #[arg(long, default_value_t = 0)]
        context_switch_cost: u32,
        #[arg(long, default_value_t = 50)]
        starvation_threshold: u32,
    },
    Benchmark {
        #[arg(long)]
        workload: PathBuf,
        #[arg(long)]
        schedulers: String,
        #[arg(long, default_value_t = 4)]
        quantum: u32,
        #[arg(long, default_value_t = 0)]
        context_switch_cost: u32,
        #[arg(long, default_value_t = 50)]
        starvation_threshold: u32,
        #[arg(long)]
        out: PathBuf,
    },
    Generate {
        #[arg(long, default_value = "mixed")]
        profile: String,
        #[arg(long, default_value_t = 25)]
        processes: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long)]
        out: PathBuf,
    },
}
