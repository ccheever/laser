# Metal display pacing

This group covers the six files in [coverage.csv](coverage.csv). The
interface below describes the scratch overlay. The coverage table
and evidence record how far it runs. Keep one lock per run. The host
retains native objects and owns mutexes, wait primitives, clocks, channels,
thread handles and weak references. K transitions use call-local loans.
Release displaced drawables after unlocking. Release a successful orphan
claim under the lock before publishing detach.

| Rust interface | K counterpart or host operation | State owner |
|---|---|---|
| DisplayUpdate (serial, arrived, target, target_presentation, drawable_id), Pending (drawable, update), matches | GmPacingCell, GmUpdate, GmPending, gm_pacing_exchange, gm_pacing_matches | K stores the pending clocks and id by bits, assigns the serial, exchanges the row and compares dimensions. The host reads the texture and retains its drawable. |
| Presented (submission, shown), INSTRUMENT_FRAMES, MetalDevice::record_presentations, presentations | gm_pacing_capacity, gm_history_target, gm_history_push, gm_history_snapshot | K chooses the slot, copies error bytes, evicts and orders results. Rust lends the storage and clones results while holding the shared lock. |
| Pacing (DisplayLink, NextDrawable, Stopping, Undetached), Paced::pacing, layer_free, pacer, MetalDevice::metal_pacing | GmPacing, GmPaced, gm_pacing_state | K selects public state and claim availability under the lock. Rust borrows the pacer and retains reasons. |
| LINK_ABSENT, link_class_available, pace_metal_layer, pace_metal_layer_inner, pace_metal_layer_with_latency | gm_pacing_start, gm_pacing_quarantine, gm_pacing_latency | Host reads weak classes and resolves the surface. K chooses the source and recovery after startup. |
| validate_latency, MetalDevice::pacer, set_metal_frame_rate, set_metal_frame_latency | gm_pacing_access, gm_pacing_latency, gm_link_step, gm_pacing_rate | K validates the raw word and controls jobs. Rust lends the layer and reply channel. |
| MetalDevice::next_display_update, display_link_updates | gm_pacing_handoff, gm_link_take, GmPacingSlot | K chooses fault, handoff, wait or timeout. The host releases the previous handoff and projects counters. |
| Slot, Shared::slot, seeded, begin_update, updated, deliver, fault, put_back, pause, resume, retire, IDLE_UPDATES | GmPacingSlot, gm_link_slot_profile, gm_link_begin, gm_link_deliver, gm_pacing_step, gm_link_retire | K stores generation, clocks and counters in the generated row and controls pending ownership, first fault and idle threshold. Rust synchronizes and applies wake and release requests. Seeds stay in tests. |
| Shared::detached, await_detached, Claim, Pacer::stop, orphan, detached, wait_detached | gm_link_detached, gm_link_retire, gm_pacing_wait | K chooses claim transfer, join and bounded waits. Host joins once and retains the outcome. |
| Pacer::start, control, next, seed | GmPacingSlot, gm_link_take, native control | Host creates the run, locks its slot and provides test hooks. K decides when to resume. |
| PacingProbe, MetalDevice::pacing_probe, created_on_pacing_thread, alive | gm_pacing_access, gm_pacing_alive | Host loads weak references and compares opaque thread identities. K counts the live loans. |
| SendDrawable, LinkConfig (rate, latency, use_ca_link, paused), delegate, frame_rate | GmPending, GmLinkConfig, gm_link_plan, gm_link_begin, gm_link_deliver, gm_pacing_rate | Host owns the Objective-C boundary. K builds the scheduling record before spawn, supplies the range and decides publication and pause. |
| LinkControl::pause, resume, retarget, set_latency, stop | GmLinkJob, gm_link_post, gm_pacing_control, gm_link_step | K constructs and validates the queued message and controls send failure and reply policy. The host posts and wakes the run loop. |
| LinkThread::start, control, resume, retarget, set_latency, stop, finished, join, thread_id, probe, Drop | GmRequest, GmCompletion, gm_link_step, gm_link_done, gm_link_retire | K controls job and shutdown decisions. Host owns spawn, SDK calls, reply transport and thread lifetime. |

The [joined overlay](../oracle/integration.py) uses this same cell for
the executor binding and the direct presentation source. The binding
shares a lazily allocated slot with its surface. The direct source
carries the cell by value. Raw clock words and the drawable token
move through gm_pacing_exchange on take, return and publication.
See [the transfer contract](../EXPORTS.md#pending-display-updates).

## Checks

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUST_TREE from the port
environment. The script checks the saved Rust observations, the live
adapter against those observations, three-arm replay, WebAssembly,
mutations, the joined Metal and painter tests and the separate window
instrument. Apple effects require macOS and the window needs an awake
console session. The lead's build reads join.txt and link.lsrk. See
[NOTES.md](NOTES.md) for the job protocol and the remaining host state.

The default check updates evidence.json for the Metal driver. Use
`./check.sh verify` for the same run without changing tracked files.
Its report goes to `$CARGO_TARGET_DIR/metal_pacing/evidence.json`.
On Linux the two Apple-only Rust seeds are replayed from saved answers.
A missing wasm-ld is recorded after the native fault checks.
On a window failure the driver runs stock Rust in an isolated Cargo
target directory. Set PACING_COMPARE_STOCK=1 to run that control
even on success. The driver checks each binary's linked slot symbol
and records its SHA-256 digest. A matching stock failure stays marked
failed and earns no additional window coverage.

* `./check.sh build` builds the group without Rust.
* `./check.sh replay` runs the committed vectors and private checks.
* `./check.sh audit` compares the binding results and their bypass controls
  and runs the K replay with 1,024 generated cases per stream. The full run uses one million.
* `./check.sh differential` writes a separate scratch result without Cargo.
* `./check.sh integrate` runs the live overlay against the joined archive.
* `./check.sh bench` times alternating optimized latency-validation pairs.
* `GM_PACING_BENCH=handoff ./check.sh bench` measures 250,000 frame
  exchanges per process, alternating an opaque token and no drawable.
  [Raw samples](oracle/handoff-baseline.csv) report elapsed nanoseconds,
  peak resident bytes and the size of the payload inside each mutex.
* `./check.sh sweeps` verifies source hashes, vector subsets, compiler and
  transitive K test inputs for 200 saved mutations without a Rust tree.
* `./check.sh faults` and `./check.sh verify-seeds` check all 38 saved
  refusals against the staged programs and their exact fault edits.
  Use `./check.sh seed gm_pacing_owner.lsrk` after changing that module
  or its vectors. Select the changed module by filename. The fast stage
  precedes the full focused replay for the slot and owner modules.
* `./oracle/sweep.sh slot owner` refreshes only the slot and owner samples.
  Select only changed suites. The other keys are cell, jobs and device.
  Record any equivalent survivors in mutation-survivors.tsv, then run
  `./check.sh sweeps`. See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md).

The differential harness includes 1,158 Rust lines and 334 K replay
lines. The Rust adapter fragments total 364 lines. The 151-line Python
overlay also inserts binding calls in the scratch copy. The benchmark adds
85 Rust lines. These files and all generated bindings are scaffolding.

The baseline takes a mixed stream of preferred latency validations.
Time alternating pairs of optimized calls, compare returned acceptance
counts and report raw elapsed ns and memory separately. No shipping
decision follows from this microbenchmark.
