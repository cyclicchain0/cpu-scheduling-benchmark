use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::process::{Burst, BurstKind, ProcessSpec};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Workload {
    pub name: String,
    pub processes: Vec<ProcessSpec>,
}

impl Workload {
    pub fn validate(&self) -> Result<()> {
        if self.processes.is_empty() {
            bail!("workload must contain at least one process");
        }

        let mut seen = std::collections::HashSet::new();
        for process in &self.processes {
            if !seen.insert(process.pid) {
                bail!("duplicate pid {}", process.pid);
            }
            if process.bursts.is_empty() {
                bail!("process {} must contain at least one burst", process.pid);
            }
            if process
                .bursts
                .first()
                .is_some_and(|burst| !is_cpu(&burst.kind))
            {
                bail!("process {} must start with a CPU burst", process.pid);
            }
            if process
                .bursts
                .last()
                .is_some_and(|burst| !is_cpu(&burst.kind))
            {
                bail!("process {} must end with a CPU burst", process.pid);
            }
            if process.bursts.iter().any(|burst| burst.duration == 0) {
                bail!("process {} contains a zero-duration burst", process.pid);
            }
            for pair in process.bursts.windows(2) {
                if matches!(
                    (&pair[0].kind, &pair[1].kind),
                    (BurstKind::Cpu, BurstKind::Cpu) | (BurstKind::Io, BurstKind::Io)
                ) {
                    bail!("process {} must alternate CPU and I/O bursts", process.pid);
                }
            }
        }
        Ok(())
    }
}

pub fn load_workload(path: impl AsRef<Path>) -> Result<Workload> {
    let path = path.as_ref();
    let data = fs::read_to_string(path)
        .with_context(|| format!("failed to read workload file {}", path.display()))?;
    let workload: Workload = serde_json::from_str(&data)
        .with_context(|| format!("failed to parse workload JSON {}", path.display()))?;
    workload.validate()?;
    Ok(workload)
}

pub fn save_workload(path: impl AsRef<Path>, workload: &Workload) -> Result<()> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create directory {}", parent.display()))?;
    }
    let data = serde_json::to_string_pretty(workload)?;
    fs::write(path, data).with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}

pub fn generate_workload(profile: &str, processes: usize, seed: u64) -> Result<Workload> {
    if processes == 0 {
        bail!("processes must be greater than zero");
    }

    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let normalized = profile.to_ascii_lowercase();
    let mut specs = Vec::with_capacity(processes);

    for index in 0..processes {
        let arrival_time = match normalized.as_str() {
            "bursty" => rng.gen_range(0..=(processes as u32 / 4).max(1)),
            _ => rng.gen_range(0..=(processes as u32 / 2).max(1)),
        };
        let priority = match normalized.as_str() {
            "priority-skewed" | "priority_skewed" => {
                if index < processes / 5 {
                    rng.gen_range(0..=1)
                } else {
                    rng.gen_range(4..=9)
                }
            }
            _ => rng.gen_range(0..=9),
        };
        let bursts = match normalized.as_str() {
            "cpu-bound" | "cpu_bound" => vec![
                cpu(&mut rng, 10, 30),
                io(&mut rng, 1, 3),
                cpu(&mut rng, 8, 24),
            ],
            "io-bound" | "io_bound" => vec![
                cpu(&mut rng, 1, 5),
                io(&mut rng, 5, 15),
                cpu(&mut rng, 1, 5),
                io(&mut rng, 4, 12),
                cpu(&mut rng, 1, 4),
            ],
            "mixed" | "priority-skewed" | "priority_skewed" | "bursty" => {
                let pairs = rng.gen_range(1..=3);
                let mut bursts = Vec::new();
                for pair in 0..pairs {
                    bursts.push(cpu(&mut rng, 2, 14));
                    if pair + 1 < pairs {
                        bursts.push(io(&mut rng, 2, 12));
                    }
                }
                bursts
            }
            other => bail!("unknown synthetic workload profile '{}'", other),
        };

        specs.push(ProcessSpec {
            pid: (index + 1) as u32,
            arrival_time,
            priority,
            bursts,
        });
    }

    specs.sort_by_key(|process| (process.arrival_time, process.pid));
    let workload = Workload {
        name: format!("generated_{}_{}", normalized.replace('-', "_"), seed),
        processes: specs,
    };
    workload.validate()?;
    Ok(workload)
}

fn cpu(rng: &mut ChaCha8Rng, min: u32, max: u32) -> Burst {
    Burst {
        kind: BurstKind::Cpu,
        duration: rng.gen_range(min..=max),
    }
}

fn io(rng: &mut ChaCha8Rng, min: u32, max: u32) -> Burst {
    Burst {
        kind: BurstKind::Io,
        duration: rng.gen_range(min..=max),
    }
}

fn is_cpu(kind: &BurstKind) -> bool {
    matches!(kind, BurstKind::Cpu)
}
