# cpu-scheduling-benchmark

A local Rust command-line tool for simulating and benchmarking CPU scheduling algorithms with configurable process workloads.

The project uses a discrete-time simulator: time advances in integer ticks, processes move through CPU and I/O bursts, and schedulers decide which ready process should run next. It is intended as a small systems programming portfolio project, not as a production OS model.

## Why CPU Scheduling Matters

CPU scheduling controls which runnable process receives CPU time. The choice affects waiting time, responsiveness, throughput, fairness, and starvation risk. Different algorithms favor different workload shapes: short jobs, interactive I/O-heavy jobs, high-priority jobs, or long CPU-bound jobs.

## Architecture

```text
CLI (clap)
  |
  +-- workload loader / generator
  |
  +-- benchmark runner
        |
        +-- simulator
              |
              +-- process control blocks
              +-- ready / blocked / completed state transitions
              +-- context-switch accounting
              +-- generic metrics collection
              |
              +-- Scheduler trait
                    |
                    +-- FCFS
                    +-- SJF
                    +-- SRTF
                    +-- Round Robin
                    +-- Priority
                    +-- Priority Aging
                    +-- MLFQ
```

The simulator owns time progression, process state, I/O blocking and unblocking, context-switch delay, and metrics. Scheduler implementations only choose among ready processes and maintain algorithm-specific state such as quantum counters or MLFQ levels.

## Supported Algorithms

- `fcfs`: First-Come, First-Served. Non-preemptive arrival order.
- `sjf`: Shortest Job First. Non-preemptive shortest next CPU burst.
- `srtf`: Shortest Remaining Time First. Preemptive shortest remaining CPU burst.
- `rr`: Round Robin. Preemptive fixed quantum.
- `priority`: Non-preemptive static priority. Lower numbers mean higher priority.
- `priority-aging`: Preemptive priority scheduling that improves effective priority while a process waits.
- `mlfq`: Multilevel Feedback Queue with multiple quantums, demotion after full quantum use, and periodic boosts.

## Workload Format

Workloads are JSON files:

```json
{
  "name": "simple",
  "processes": [
    {
      "pid": 1,
      "arrival_time": 0,
      "priority": 2,
      "bursts": [
        { "kind": "cpu", "duration": 5 },
        { "kind": "io", "duration": 3 },
        { "kind": "cpu", "duration": 4 }
      ]
    }
  ]
}
```

Rules:

- Each process starts with a CPU burst.
- Burst durations must be positive integers.
- Lower priority values represent higher priority.
- I/O bursts block the process until their duration has elapsed.

Example workloads are under `examples/workloads/`.

## CLI Usage

Run a single scheduler:

```bash
cargo run -- run \
  --scheduler rr \
  --workload examples/workloads/simple.json \
  --quantum 4 \
  --context-switch-cost 1
```

Benchmark multiple schedulers:

```bash
cargo run -- benchmark \
  --workload examples/workloads/mixed.json \
  --schedulers fcfs,sjf,srtf,rr,priority,priority-aging,mlfq \
  --quantum 4 \
  --context-switch-cost 1 \
  --out results/
```

Generate a synthetic workload:

```bash
cargo run -- generate \
  --profile mixed \
  --processes 100 \
  --seed 42 \
  --out examples/workloads/generated_mixed.json
```

Supported synthetic profiles:

- `mixed`
- `cpu-bound`
- `io-bound`
- `priority-skewed`
- `bursty`

## Metrics

- Average waiting time: mean ticks spent in the ready queue.
- Average turnaround time: mean completion time minus arrival time.
- Average response time: mean first CPU start time minus arrival time.
- Throughput: completed processes per simulation tick.
- CPU utilization: percentage of ticks spent executing CPU bursts.
- Context switches: number of process-to-process dispatch changes after the first dispatch.
- Starvation count: number of processes whose longest continuous ready wait meets the starvation threshold.
- Total simulation time: final tick when all processes have completed.

## Example Output

Single run output format:

```text
Scheduler                 rr
Total time                <ticks>
Average waiting time      <ticks>
Average turnaround time   <ticks>
Average response time     <ticks>
Throughput                <completed per tick>
CPU utilization           <percent>
Context switches          <count>
Starvation count          <count>
```

Benchmark output format:

```text
scheduler            time       wait       turn       resp       cpu%       cs   starve
fcfs              <ticks>     <avg>      <avg>      <avg>      <pct>  <count>  <count>
sjf               <ticks>     <avg>      <avg>      <avg>      <pct>  <count>  <count>
srtf              <ticks>     <avg>      <avg>      <avg>      <pct>  <count>  <count>
rr                <ticks>     <avg>      <avg>      <avg>      <pct>  <count>  <count>
priority          <ticks>     <avg>      <avg>      <avg>      <pct>  <count>  <count>
priority-aging    <ticks>     <avg>      <avg>      <avg>      <pct>  <count>  <count>
mlfq              <ticks>     <avg>      <avg>      <avg>      <pct>  <count>  <count>
```

Benchmark command writes:

- `results/benchmark.json`
- `results/benchmark.csv`

## Development

Run formatting:

```bash
cargo fmt
```

Run tests:

```bash
cargo test
```

Run Clippy:

```bash
cargo clippy --all-targets -- -D warnings
```

## Limitations

- The simulator is discrete-time and intentionally simplified.
- It models CPU and I/O burst ordering, not device-level I/O contention.
- Context-switch cost is a fixed tick delay.
- MLFQ parameters are currently fixed in code: queue quantums `[2, 4, 8]` and boost interval `25`.
- Metrics are deterministic for a fixed workload, seed, and CLI configuration.

## Future Improvements

- Add CLI flags for MLFQ queue count, quantums, and boost interval.
- Add timeline export for Gantt chart rendering.
- Add per-process metrics output.
- Add workload validation for stricter CPU/I/O alternation.
- Add property tests for scheduler invariants.
