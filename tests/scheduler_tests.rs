use cpu_scheduling_benchmark::process::{
    Burst, BurstKind, ProcessControlBlock, ProcessSpec, ProcessState,
};
use cpu_scheduling_benchmark::schedulers::priority::PriorityScheduler;
use cpu_scheduling_benchmark::schedulers::sjf::SjfScheduler;
use cpu_scheduling_benchmark::schedulers::srtf::SrtfScheduler;
use cpu_scheduling_benchmark::schedulers::Scheduler;

fn pcb(pid: u32, arrival_time: u32, priority: i32, cpu_duration: u32) -> ProcessControlBlock {
    let mut process = ProcessControlBlock::new(ProcessSpec {
        pid,
        arrival_time,
        priority,
        bursts: vec![Burst {
            kind: BurstKind::Cpu,
            duration: cpu_duration,
        }],
    });
    process.state = ProcessState::Ready;
    process
}

#[test]
fn sjf_selects_shortest_next_cpu_burst() {
    let processes = vec![pcb(1, 0, 2, 8), pcb(2, 1, 2, 3), pcb(3, 2, 2, 5)];
    let ready = vec![0, 1, 2];
    let mut scheduler = SjfScheduler;

    assert_eq!(scheduler.select(&ready, &processes, None, 0), Some(1));
}

#[test]
fn srtf_preempts_when_ready_process_has_less_remaining_time() {
    let mut processes = vec![pcb(1, 0, 2, 8), pcb(2, 1, 2, 3)];
    processes[0].state = ProcessState::Running;
    processes[0].remaining_in_burst = 6;
    let ready = vec![1];
    let mut scheduler = SrtfScheduler;

    assert_eq!(scheduler.select(&ready, &processes, Some(0), 1), Some(1));
}

#[test]
fn priority_selects_lowest_priority_number() {
    let processes = vec![pcb(1, 0, 5, 4), pcb(2, 1, 1, 4), pcb(3, 2, 3, 4)];
    let ready = vec![0, 1, 2];
    let mut scheduler = PriorityScheduler;

    assert_eq!(scheduler.select(&ready, &processes, None, 0), Some(1));
}
