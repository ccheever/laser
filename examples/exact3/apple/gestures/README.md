# Apple gesture session

This group covers apple/src/gestures.rs at the Exact3 pin. The public
interface below is the implementation plan. See coverage.csv and
evidence.json for the portion verified. All names in the K column carry
the prefix `apple_gesture_` except types and constants. A C entry with
the prefix `exact_gesture_` shares the operation named for its suffix.

| Rust interface, including C suffix | K operation or type | Publication and release |
|---|---|---|
| SCROLL_ALLOW_SIMULTANEOUS, SCROLL_REQUIRE_FAILURE, SCROLL_BLOCK_INTERCEPT | APPLE_GESTURE_SCROLL_ALLOW_SIMULTANEOUS, APPLE_GESTURE_SCROLL_REQUIRE_FAILURE, APPLE_GESTURE_SCROLL_BLOCK_INTERCEPT | Static bits 1, 2, 4 |
| BRIDGE_STATE_POSSIBLE, BRIDGE_STATE_BEGAN, BRIDGE_STATE_CHANGED, BRIDGE_STATE_ENDED, BRIDGE_STATE_CANCELLED | APPLE_GESTURE_BRIDGE_STATE_POSSIBLE, APPLE_GESTURE_BRIDGE_STATE_BEGAN, APPLE_GESTURE_BRIDGE_STATE_CHANGED, APPLE_GESTURE_BRIDGE_STATE_ENDED, APPLE_GESTURE_BRIDGE_STATE_CANCELLED | Static states 0 through 4 |
| AppleGestureSession, Default::default, new, session_create, session_free | AppleGesture, session_create, session_free | One exclusive owner of the iOS motion runtime, engine, last batch and two queues. Free releases all five |
| observe, observe_when_idle, observe_style | clock, observe, observe_when_idle, observe_style | Engine publishes successful observations and frames. Height needs a height program for style updates |
| register_dsl, primary_gesture_id | register_dsl, primary_gesture_id | Runtime owns bindings. Return program IDs to Rust and the first primary gesture ID to C |
| sample_transform, handoff_bounds | sample_transform, handoff_bounds | Caller owns six samples or the two bounds |
| scroll_arbitration | scroll_arbitration | Arena lends its decision |
| step_pointer, advance, next_deadline | step_pointer, advance, next_deadline | Borrow hits on down. A successful batch replaces last events. Last lifecycle wins |
| remove, detach_node | remove, detach_node | Unregister cancels holds. Detach also removes engine slots and purges both pending queues for that node before publishing cancellation |
| last_events | last_events | Borrow until the next batch or free |
| take_haptics, take_commits, ExactGestureCommitEmit | take_haptics, take_commits, commit | Independent FIFO drains. C takes a haptic prefix and consumes the entire commit queue even without an emitter. Payload expires at callback return |
| reorder_sync_snapshot, ExactReorderHandleEmit | reorder_sync_snapshot, handle | Snapshot lends AppleReorderRow and ID bytes. Stage UTF-8, lists, stable logical order and handles before publishing to the runtime |
| ExactReorderListQuery, reorder_refresh | viewport, reorder_refresh | Borrow nine geometry components per callback. Failed refresh can cancel a touch |
| reorder_step_pointer, reorder_cancel, reorder_reject_hold | reorder_step_pointer, reorder_cancel, reorder_reject_hold | Runtime owns armed, drag, hold and settling states |
| reorder_autoscroll, reorder_lifted | reorder_autoscroll, reorder_lifted | Caller owns hint and overlay output buffers |
| reorder_sibling_offsets, ExactReorderOffsetEmit | reorder_sibling_offsets | Emit one borrowed offset per active row |
| reorder_available_actions, ExactReorderTargetEmit, reorder_step_action | reorder_available_actions, reorder_step_action | Borrow target IDs during callback. An accepted action queues a commit |

The host converts physical pointers, lends backing allocations, projects
typed motion requests and invokes callbacks. No global session registry.
Run `./check.sh` with the tool environment in PORTING.md and RUST_TREE
pointing at the pinned workspace. Use `./check.sh bench` for paired samples.

## Implementation boundary

The six K files in join order own the lifecycle result, the engine
observation and registration sequence, target comparison, held and height
queries, sample defaults, FIFO reservation and publication, detach
compaction, drain sizes, reorder row selection and order, UTF-8 and geometry
checks, refresh decisions and output fields. The K join imports the lead's
types. The provider lends the frozen row and string during the visitor.
Motion is the vendored K dependency, built with a separate symbol prefix.

The five header words are two owner-local slots and three published
counts. Slot 1 names the engine and slot 2 the runtime of the containing
session. Indices into payload vectors are private to that session. K
reserves both queue sizes before either is published. A transfer word
selects an old item or an event in the new batch. All seven synchronous
callback kinds use the same per-session cursor. The request identifies the
operation, generation, ticket and loan. Native callbacks cannot suspend.

The generated native session holds one AppleGestureStore. Five K arenas retain haptic nodes and kinds, commit nodes, packed payload
rows and variable-length bytes. Detach compacts those bytes in place.
The store uses u32 counts. The generated native owner methods reject
single slice arguments longer than i32::MAX. K packs nine commit
wire variants into seven words per row and a byte pool. Optional keys
distinguish absent and empty strings. The host projects typed commits
on entry and drain. K validates each text range before publication.
The motion cursor matches operation, session, generation and ticket.
An idle style observation compares every component of the motion value,
including its colour space.

The shared K helpers come from the lead’s hooks, queues and reorder
modules. The portable join imports them as siblings, including queues
under the name gesture_loans.lsrk. The native owner driver accepts only
declarations in siblings. Its build therefore joins the published bodies
in scratch after the import from types.lsrk. The guest tests and the
native build use the same definitions.

The owner stores the latest event IDs, visited rows and UTF-8 bytes.
It stages motion fields in AppleGestureFrame records and keeps text in
frame_text. plan_batch reads the staged haptic tags. append_batch copies
commit descriptors and their text into the independent pending queue.
read_event projects the complete staged payload for comparison with Rust.
The next begin_events clears the staged records without draining commits.
An event ID indexes the provider’s typed batch. The high tag
bit marks a loan so haptic and commit tags do not enqueue twice.
The shared hook begins each visit and haptic transfer. Finish consumes
only matching completions. Projection of a descriptor uses a caller
buffer, then the owner clears both visitor arenas.

This is a partial port. The Rust adapter stores the typed engine, runtime
and last event batch. It lends scratch space for column projections,
constructs dependency descriptors, invokes motion operations and walks
emitters. It checks foreign pointers and maps typed errors. The typed
last batch must outlive the getter. See repro/event_loan.lsrk for the
compiler rejection of a borrowed owner result. A numeric index names an
event but cannot supply the Rust borrow by itself.

## Checks

Run with the workspace tool environment, including K_PIN, EXACT3_PIN,
RUSTUP_TOOLCHAIN, CARGO_TARGET_DIR, LASER_CACHE_DIR, LASER and
LASER_LEAN_CHECK. Keep the pinned Rust checkout at RUST_TREE. The commands
use the same toolchain for the isolated cases and Cargo workspace.

* `./check.sh build` verifies and builds the two native K archives without
  reading Rust sources. APPLE_LIBRARIES optionally receives both paths.
* `./check.sh record` regenerates the reference vectors. Review any diff.
* `./check.sh` checks the stock answers on native and Wasm, compares
  the adapted executable and runs focused and full Cargo suites. Each
  of the 23 C entries is skipped and also replaced with its stock Rust
  implementation after an unrelated K call. Twelve entries also expose a changed K result at the C boundary.
  The scroll mask and drop limit controls test discarded results. The generator
  compares a million registration inputs, a million text splits and
  319 floating-point rows, including an optimized Rust zero-tie probe.
  If the image suite fails, the command compares compiler diagnostics
  with the original workspace and test names with the stock Swift
  controls. Both session visitor tests and the separate Cargo image
  consumer must pass. A matching stock failure set leaves full_suite
  false. See evidence.json for the actual exits and diagnostics.
* `./check.sh differential` stops after the focused tests. It cannot
  establish a full integration result.
* `./check.sh bench` prints alternating pairs and writes baseline.json.
  One warmup pair is excluded from the seven stored pairs.

The sweep runner verifies the compiler pin and SHA-256 of the local
implementation, its replay inputs, the shared and vendored files and
the TSV. A clean build can use matching committed results. Only bridge
and store changed in this pass. They use 40 faults each. The other four
files keep their 24-fault samples. Each new fault runs a fixed-vector
Wasm subset before the full replay. oracle/boundary.lsrk has a common
section and extra cases per implementation. Normal replay runs them all.

The store sweep also calls oracle/limits.py. It repeats three allocation
probes on Wasm using a fresh owner with explicit arena budgets for cues,
descriptors, staged text and pending bytes. The result is recorded in
rung2.mutation_provenance.store.bounded_owner.

To force a file after a group build,
set TMPDIR to the pin-specific output directory and run
`python3 -B oracle/mutations.py store` (or another local file stem).

The oracle directory is scaffolding. The adapter has 1,238 Rust lines.
The rest has 959 Rust lines, 1,064 Python lines, 14 JavaScript lines and
811 K test lines. The launcher has eight shell lines. There are 191
recorded rows. The 843 local implementation lines exclude the unchanged
vendor tree, the lead's shared types, the reproducer and generated bindings.


Floating inputs are recorded as bits. A NaN result is compared by class
where the trace can produce one. Signed zeros and finite output values
retain their bit patterns. The clock fixture uses NaN as an input and
compares the resulting finite clock bit for bit.
