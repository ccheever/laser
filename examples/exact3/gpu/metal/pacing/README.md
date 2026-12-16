# Metal display pacing

This group covers the six files in [coverage.csv](coverage.csv). The
interface below is the target for the scratch overlay. The coverage table
and evidence record how far it runs. Keep one lock per run. The host
retains native objects and owns mutexes, wait primitives, clocks, channels,
thread handles and weak references. K transitions use call-local loans.
Release displaced drawables after unlocking. Release a successful orphan
claim under the lock before publishing detach.

| Rust interface | K counterpart or host operation | State owner |
|---|---|---|
| DisplayUpdate (serial, arrived, target, target_presentation, drawable_id), Pending (drawable, update), matches | GmUpdate, GmPending, gm_pacing_matches | K assigns the serial and compares measured dimensions. The host reads the texture and retains its drawable. |
| Presented (submission, shown), INSTRUMENT_FRAMES, MetalDevice::record_presentations, presentations | GmPresented, GmPresentationLog, gm_pacing_capacity | K sets capacity. The surface group owns callback insertion. Rust stores and clones ordered results and SDK errors. |
| Pacing (DisplayLink, NextDrawable, Stopping, Undetached), Paced::pacing, layer_free, pacer, MetalDevice::metal_pacing | GmPacing, GmPaced, gm_pacing_state | K selects public state and claim availability under the lock. Rust borrows the pacer and retains reasons. |
| LINK_ABSENT, link_class_available, pace_metal_layer, pace_metal_layer_inner, pace_metal_layer_with_latency | gm_pacing_start, gm_pacing_latency | Host reads weak classes and resolves the surface. K chooses the source and recovery after startup. |
| validate_latency, MetalDevice::pacer, set_metal_frame_rate, set_metal_frame_latency | gm_pacing_latency, gm_link_step, gm_pacing_rate | K validates the raw word and controls jobs. Rust lends the layer and reply channel. |
| MetalDevice::next_display_update, display_link_updates | gm_link_take, gm_pacing_step, GmLink | K chooses fault, handoff, wait or timeout. The host releases the previous handoff and projects counters. |
| Slot, Shared::slot, seeded, begin_update, updated, deliver, fault, put_back, pause, resume, retire, IDLE_UPDATES | GmPacingSlot, gm_link_begin, gm_link_deliver, gm_pacing_step, gm_link_retire | K controls callback generation, pending ownership, first fault and idle threshold. Rust synchronizes and applies wake and release requests. Seeds stay in tests. |
| Shared::detached, await_detached, Claim, Pacer::stop, orphan, detached, wait_detached | gm_link_detached, gm_link_retire, gm_pacing_wait | K chooses claim transfer, join and bounded waits. Host joins once and retains the outcome. |
| Pacer::start, control, next, seed | GmPacingShared, gm_link_take, GmLinkControl | Host creates the run, locks its slot and provides test hooks. K decides when to resume. |
| PacingProbe, MetalDevice::pacing_probe, created_on_pacing_thread, alive | GmProbe, gm_pacing_alive | Host loads weak references and compares opaque thread identities. K counts the live loans. |
| SendDrawable, LinkConfig (rate, latency, use_ca_link, paused), delegate, frame_rate | GmPending, GmLinkConfig, gm_link_begin, gm_link_deliver, gm_pacing_rate | Host owns the Objective-C boundary. K supplies the range, publication and pause decision. |
| LinkControl::pause, resume, retarget, set_latency, stop | GmLinkJob, gm_link_step | K controls send failure and reply policy. The host posts and wakes the run loop. |
| LinkThread::start, control, resume, retarget, set_latency, stop, finished, join, thread_id, probe, Drop | GmLinkThread, gm_link_step, gm_link_retire | K controls job and shutdown decisions. Host owns spawn, SDK calls, reply transport and thread lifetime. |

## Checks

Run `./check.sh` with the port environment and RUST_TREE set to the
pinned Exact3 tree. The lead's joined check consumes join.txt, link.lsrk
and oracle/overlay.py. Scaffolding initially includes 155 Rust oracle
lines and 41 Rust adapter lines. Neither counts as ported.

The baseline workload is a mixed stream of preferred latency validations.
Time alternating pairs of optimized calls, compare returned acceptance
counts, report raw elapsed ns and memory separately. No shipping decision
follows from this microbenchmark.
