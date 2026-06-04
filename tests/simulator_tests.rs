use cpu_scheduling_benchmark::benchmark::run_scheduler;
use cpu_scheduling_benchmark::process::{Burst, BurstKind, ProcessSpec};
use cpu_scheduling_benchmark::schedulers::SchedulerKind;
use cpu_scheduling_benchmark::workload::Workload;

fn cpu(duration: u32) -> Burst {
    Burst {
        kind: BurstKind::Cpu,
        duration,
    }
}

fn io(duration: u32) -> Burst {
    Burst {
        kind: BurstKind::Io,
        duration,
    }
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 0.001,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn fcfs_computes_basic_metrics_without_io() {
    let workload = Workload {
        name: "unit".to_string(),
        processes: vec![
            ProcessSpec {
                pid: 1,
                arrival_time: 0,
                priority: 2,
                bursts: vec![cpu(5)],
            },
            ProcessSpec {
                pid: 2,
                arrival_time: 1,
                priority: 1,
                bursts: vec![cpu(3)],
            },
            ProcessSpec {
                pid: 3,
                arrival_time: 2,
                priority: 3,
                bursts: vec![cpu(2)],
            },
        ],
    };

    let metrics = run_scheduler(&workload, SchedulerKind::Fcfs, 4, 0, 50).unwrap();

    assert_eq!(metrics.total_simulation_time, 10);
    assert_eq!(metrics.context_switch_count, 2);
    assert_close(metrics.average_waiting_time, 10.0 / 3.0);
    assert_close(metrics.average_response_time, 10.0 / 3.0);
    assert_close(metrics.average_turnaround_time, 20.0 / 3.0);
    assert_close(metrics.cpu_utilization, 100.0);
}

#[test]
fn simulator_blocks_and_unblocks_for_io() {
    let workload = Workload {
        name: "io".to_string(),
        processes: vec![ProcessSpec {
            pid: 1,
            arrival_time: 0,
            priority: 0,
            bursts: vec![cpu(2), io(3), cpu(2)],
        }],
    };

    let metrics = run_scheduler(&workload, SchedulerKind::Fcfs, 4, 0, 50).unwrap();

    assert_eq!(metrics.total_simulation_time, 7);
    assert_close(metrics.cpu_utilization, 4.0 * 100.0 / 7.0);
    assert_close(metrics.average_turnaround_time, 7.0);
}

#[test]
fn context_switch_cost_adds_idle_time() {
    let workload = Workload {
        name: "switch".to_string(),
        processes: vec![
            ProcessSpec {
                pid: 1,
                arrival_time: 0,
                priority: 0,
                bursts: vec![cpu(2)],
            },
            ProcessSpec {
                pid: 2,
                arrival_time: 0,
                priority: 0,
                bursts: vec![cpu(2)],
            },
        ],
    };

    let metrics = run_scheduler(&workload, SchedulerKind::Fcfs, 4, 1, 50).unwrap();

    assert_eq!(metrics.context_switch_count, 1);
    assert_eq!(metrics.total_simulation_time, 5);
    assert_close(metrics.cpu_utilization, 80.0);
}

#[test]
fn round_robin_preempts_at_quantum() {
    let workload = Workload {
        name: "rr".to_string(),
        processes: vec![
            ProcessSpec {
                pid: 1,
                arrival_time: 0,
                priority: 0,
                bursts: vec![cpu(5)],
            },
            ProcessSpec {
                pid: 2,
                arrival_time: 0,
                priority: 0,
                bursts: vec![cpu(3)],
            },
        ],
    };

    let metrics = run_scheduler(&workload, SchedulerKind::Rr, 2, 0, 50).unwrap();

    assert_eq!(metrics.total_simulation_time, 8);
    assert_eq!(metrics.context_switch_count, 4);
    assert_close(metrics.average_response_time, 1.0);
}
