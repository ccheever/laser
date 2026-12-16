# Vulkan frame clock

This group owns the 11 paths in coverage.csv. The interface below assigns
work across the executor, callback thread and queue. The ledger records which
parts have executable evidence. Each loan belongs to a single source, device
or worker. Hold the sink lock during publication and release it before doing
a native callback, park or join. Never publish a failed loan.

| Rust interface | K interface | State and effects |
|---|---|---|
| DisplayUpdate { at, target, period }, UpdateRequest | GvUpdate, run in GvUpdateCallback | The source posts one borrowed run. A delivered display update belongs to the one-slot handoff. |
| UpdateSink::default, clone, requested, post_callback | gv_sink_publish | A zeroed loan per sink. Clones share it under one host mutex. K gates posts on thread, terminal, backlog and outstanding request. |
| UpdateSink::publish, observed, timeline | gv_sink_publish, gv_clock_timeline, gv_clock_target, gv_clock_observe | K selects timeline getters and preserves the greatest target and measured interval. The host reads each getter outside the lock. K rechecks the run before publication. |
| UpdateSink::fail, exited | gv_sink_publish | K retains the first fault and decides when to wake. The host keeps its UTF-8 payload alive through consumption. |
| UpdateSource::now, start, ready, resume, stop, end, park | gv_source_step, gv_executor_step, gv_clock_ns | The implementor performs each requested clock, channel, thread and park operation. K owns deadlines, readiness probes and retry. |
| VulkanFrameExecutor::with_source, FrameExecutor::Binding, updates, wait | gv_source_step, gv_executor_step, gv_clock_rearm | One executor owns its source, rate, phase and readiness. Update carries no image binding. |
| FrameExecutor::poll_by, expires | gv_clock_poll_by, gv_clock_timing | One observer per device. Core owns each chain FIFO through gv_timing_step. |
| FrameExecutor::visible, rate, register | gv_clock_mode, gv_executor_step, queue provider | Only a live surface accepts visibility and only a successful platform request changes the cap. Manifest registration belongs to the queue. |
| FrameExecutor::end_generation, recover, close_retained_generation, Drop | gv_clock_generation | The executor holds the closing device, then its reopen handle and replies. Queue and present own physical teardown. |
| worker::Control::stop, Worker::new, control, ready, close, stop, Drop | gv_clock_worker, gv_join_step | K owns stop, pending and collected status. The host stores thread, control, channel and join handles. |
| ALOOPER_POLL_ERROR, poll_continues | gv_clock_poll | The sink receives a terminal error on −4. |
| Warmth::TRACKED, began, ended, Untracked, AtomicUsize | gv_clock_mode | Plain has no counter. Host synchronization protects the paced count. |
| Mode::Warmth, PoolCache, PACED, shown, pacing, Plain, Paced | GvMode, gv_clock_mode, gv_clock_timing | The queue owns visibility, deadline, optional native timing handle, chain map and pending set. Paced selects dedicated pools. |
| monotonic_ns | gv_clock_ns | OS binding supplies raw samples. K checks status and converts to nanoseconds. |
| AndroidWindow::from_owned_raw, set_rate, Drop, GraphicsQueue::attach_android_surface | gv_clock_android | One transferred NDK reference. A surface retains an additional reference until destruction. The host performs Vulkan and NDK calls. |
| AndroidUpdateSource::default and UpdateSource methods, VulkanFrameExecutor::android | gv_clock_android, gv_source_step, gv_clock_worker, gv_sink_publish | Android selects platform 4. Host supplies the dynamic loader, looper, native callback and worker primitives. |

Run `./check.sh` with the port environment and RUST_TREE pointing to the
pinned checkout. `./check.sh bench` measures target phase over matched
timestamps with alternating optimized runs, comparing checksums and
reporting raw nanoseconds and fixed storage. Timing is descriptive.

The starting harness contains 65 lines of Rust and 9 lines of staging.
Generated bindings and the shared group runner are excluded.
