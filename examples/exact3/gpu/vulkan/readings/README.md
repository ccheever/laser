# Vulkan readings

K checks the actual opened directory owner and mode, derives the three launch durations in milliseconds and selects thermal discard status. Rust still performs file operations and clock sampling, formats messages and drives the benchmark. The isolated Unix test exposes the locked rustix dependency to Darwin. The original reading test bodies are unchanged.

Run `./check.sh` with the port environment sourced and RUST_TREE set to the
pinned checkout. See coverage.csv for the file boundaries and evidence.json
for the commands and observed counts. The Rust oracle here has 66 handwritten
lines, excluding the pinned sources, generated bindings and common harness.
The local Python staging code has 21 lines.

The physical reading runner depends on baked fixtures, real Vulkan and wgpu submissions and Linux or Android counters. The pinned validator is absent and the recording examples do not run on Darwin. The judge of saved records is a Rust control. No new device reading is claimed.

    cargo check --manifest-path gpu/Cargo.toml --offline --locked -p exact-gpu-vulkan --features corpus --examples

## Interface and ownership

The ledger distinguishes plans from measured behavior. All calls borrow
their input. The invoking process reserves the output loans. K alone
advances the continuation, publishes the result or schedules cleanup.
A completion belongs to one generation and ticket. On a trap discard
unpublished data and treat its cost as unknown.

| Rust item | K entry or oracle role | Owner |
|---|---|---|
| matched_vulkan::main | gv_reading_step, matched mode | K orders device creation, manifest registration, quad check and release. Host supplies paths, bytes and device effects. |
| reading::main | gv_readings_entry | K selects platform dispatch. Host provides the target. |
| reading::run | gv_reading_step, gv_readings_spans, gv_readings_thermal | K schedules qualified work, reads observations and selects exit codes. Host lends device and clock handles. |
| ffi::thread_cpu_ns, counter, warm | host completions | Platform clock, perf and Vulkan calls. Cache provenance must be established before warm open. |
| private::directory, saved | gv_readings_cache, gv_readings_directory | K owns open order, descriptor handoff and refusal. The Unix host holds descriptors during calls. |
| admission::frame_cell and frame_bar_tests | measurements gm_admit, gm_work, gm_verdict | Rust retains the test inputs and checks. Measurements owns evidence and verdicts. |
| launch_table_tests | Rust probe table controls | The test itself owns the table reconstruction and checks the README. |
| laps::{STRIDE,Phase,PHASES,Call,CALLS,Fault,cpu_ns,Sums,Laps,Native} | Rust corpus instrumentation | Rust owns clock reads, counters, lap markers and guard drop. |
| probe, probe_frame::ffi::thread_cpu_ns, probe_models | Rust corpus tests | The corpus owns fixtures and device traces. |
| probe_pipeline::{words,afresh,GroupLayout::flagged} | Rust model injection | The corpus owns shader and layout trials. |
| probe_threads::{setting,opening,warm,submitted,warmed,print} | Rust corpus probes | The test harness owns thread placement observations. |

The timing workload is repeated conversion of the same three launch
spans. Compare optimized elapsed nanoseconds in alternating order, verify
a checksum and collect process peak RSS. No shipping performance claim.
