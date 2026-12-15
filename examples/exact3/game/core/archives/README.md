# Game core archives

This is the archives group of [game core](../PLAN.md). The ledger uses the
six physical line counts from the lane brief. Names below are the interface
contract. See coverage.csv for implementation and evidence status.

| Rust item | K entry or representation | Owner |
|---|---|---|
| function `assemble_autosave` | `gc_assemble_autosave` | Archive publishes status, counts or bytes only on ordinary return |
| function `compact_save` | `gc_compact_save` | Archive publishes status, counts or bytes only on ordinary return |
| enum `AutosaveError` &nbsp; Store (0), Decode (0), Corrupt (0), NoCommittedRoot, InvalidPrefix, StaleHistory · impl Clone, Debug, Display, Eq, Error, From, PartialEq, StructuralPartialEq | `GcAutosaveError` | K selects the message and includes the provider’s rendered detail |
| struct `AutosaveDelta` · impl Clone, Debug | `GcAutosaveDelta` | Capture owns revision, counts and detached dirty sections |
| function `AutosaveDelta::captured_revision` | `gc_autosave_delta_captured_revision` | Capture owns revision, counts and detached dirty sections |
| function `AutosaveDelta::spans_encoded` | `gc_autosave_delta_spans_encoded` | Capture owns revision, counts and detached dirty sections |
| function `AutosaveDelta::rows_encoded` | `gc_autosave_delta_rows_encoded` | Capture owns revision, counts and detached dirty sections |
| struct `AutosaveStats` (generation, attempt, spans_encoded, rows_encoded, compacted_spans, delta_bytes, root_bytes, puts, reclaimed_blobs) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcAutosaveStats` | Archive publishes status, counts or bytes only on ordinary return |
| struct `AutosaveTracker` | `GcAutosaveTracker` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| function `AutosaveTracker::new` | `gc_autosave_tracker_new` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| function `AutosaveTracker::open` | `gc_autosave_tracker_open` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| function `AutosaveTracker::adopt_loaded_sim` | `gc_autosave_tracker_adopt_loaded_sim` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| function `AutosaveTracker::invalidate_history` | `gc_autosave_tracker_invalidate_history` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| function `AutosaveTracker::is_uncertain` | `gc_autosave_tracker_is_uncertain` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| function `AutosaveTracker::reclaim_owed` | `gc_autosave_tracker_reclaim_owed` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| function `AutosaveTracker::capture_delta` | `gc_autosave_tracker_capture_delta` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| function `AutosaveTracker::commit` | `gc_autosave_tracker_commit` | Tracker owns history, two validated roots, attempt credit and outstanding reclaim |
| struct `FrozenSnapshot` · impl Clone, Debug, Eq, PartialEq, StructuralPartialEq | `GcFrozenSnapshot` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `FrozenSnapshot::identity` | `gc_frozen_snapshot_identity` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `FrozenSnapshot::tick` | `gc_frozen_snapshot_tick` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `FrozenSnapshot::uncompressed_bytes` | `gc_frozen_snapshot_uncompressed_bytes` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `FrozenSnapshot::supplied_content` | `gc_frozen_snapshot_supplied_content` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `FrozenSnapshot::to_save_bytes` | `gc_frozen_snapshot_to_save_bytes` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `FrozenSnapshot::open` | `gc_frozen_snapshot_open` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `FrozenSnapshot::open_with_content` | `gc_frozen_snapshot_open_with_content` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `Sim::freeze` | `gc_sim_freeze` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| function `Sim::freeze_with_content` | `gc_sim_freeze_with_content` | Snapshot owns immutable uncompressed bytes and supplied bundles until final release |
| struct `SaverStatus` (last_committed_tick, pending, last_error) · impl Clone, Debug, Default, Eq, PartialEq, StructuralPartialEq | `GcSaverStatus` | Worker owns pending pins, FIFO, completion and first unreported error |
| struct `BackgroundSaver` · impl Drop | `GcBackgroundSaver` | Worker owns pending pins, FIFO, completion and first unreported error |
| function `BackgroundSaver::spawn` | `gc_background_saver_spawn` | Worker owns pending pins, FIFO, completion and first unreported error |
| function `BackgroundSaver::submit_keep` | `gc_background_saver_submit_keep` | Worker owns pending pins, FIFO, completion and first unreported error |
| function `BackgroundSaver::submit_put_raw` | `gc_background_saver_submit_put_raw` | Worker owns pending pins, FIFO, completion and first unreported error |
| function `BackgroundSaver::submit_update` | `gc_background_saver_submit_update` | Worker owns pending pins, FIFO, completion and first unreported error |
| function `BackgroundSaver::submit_drop` | `gc_background_saver_submit_drop` | Worker owns pending pins, FIFO, completion and first unreported error |
| function `BackgroundSaver::poll_status` | `gc_background_saver_poll_status` | Worker owns pending pins, FIFO, completion and first unreported error |
| function `BackgroundSaver::flush` | `gc_background_saver_flush` | Worker owns pending pins, FIFO, completion and first unreported error |

The save provider owns the typed simulation, encoding and load. The store
provider owns durable operations. The native host schedules workers, lends
backing memory, transports opaque game values and invokes caller transforms.
K decides admission, output lengths, coalescing, failure and publication.
For a failed put the tracker keeps the prior baseline, marks uncertainty
and recovers before attempting another publication. The two retained roots
protect all referenced blobs from reclamation.

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md)
and RUST_TREE pointing to the pinned checkout. Use `./check.sh build` for
a standalone build and `./check.sh bench` for raw optimized sample pairs.

## Checking the archive boundary

Run `./check.sh audit` for the additional deterministic kmutate sample.
It compares six faults per production file with oracle/audit.tsv.
A timeout or an unexplained survivor fails the command. The two
equivalent mutations are described in mutation-survivors.tsv. The
ordinary command runs the selected behavioral mutations, the generated
comparison, the bypass controls, and both Cargo suites. An independent
production build needs only the K sources and compiler. The comparison
also uses the pinned Rust tree, Cargo, Python 3, Node and the workspace’s pinned Bun.

For eight additional provider bypasses, run
`python3 oracle/providers.py "$out"` after the ordinary check. Set
`out` to the build directory printed on its first line and use the same
Rust tree and Cargo target. This checks the original supplied-content
game through two commits. It compares both clients before bypassing a
single generated call per trial. These results are separate from the
48 bypasses in evidence.json.

The production manifest contains 1,467 K lines. The adapter has 1,129 Rust
lines and 66 script lines. Other oracle sources, including vector literals,
replay and measurement, occupy 1,951 lines. None of the adapter or oracle
lines count toward port coverage. The original Rust tests remain in place.
Their input copies supply the recording harness. In an isolated workspace
the overlay replaces the four implementation files, retaining the public
Rust types, error conversions and the inline overflow test. The changed
workspace runs the original test sources and exact-game-foresight.

## Ownership and lifetime

The root read cursor emits request 1 to fetch a slot and request 2 to
assemble a validated candidate. Status 4 means there are no candidates
left. Missing or corrupt data advances the cursor. A transport refusal
aborts the operation. K constructs the sorted batch of delta requests and
the host concatenates the replies. K drops a candidate on a malformed run
and chooses the next slot. The tracker reserves observed attempts even if
a referenced delta failed validation.

The adapter allocates and retries backing vectors, pins Rust values and
calls the user's Store. K owns all offsets, counts, section order, digests,
compression, queue transitions and the choice of durable writes. A failed
candidate never becomes the baseline. Queue submissions pin a payload by
slot until K replaces it or dispatches it to the worker. A successful
completion publishes the tick. Flush acknowledges the first error once.

### Capture and publication

`gc_archives_capture` allocates row numbers and gives the host the two
table sizes. Lend zeroed entry and part tables for one capture. A group
request supplies a column shape or an allocator count. For incremental
captures `gc_archives_dirty` selects the matching dirty list. Page replies
record either a span or a deletion. A missing page in a full capture
consumes no table space. Resource replies carry a digest, absence, new
bytes or the unchanged tag. Small-section requests visit args, optional
content args, pending input, messages, cues and capability pairs. K
records offsets and finalizes metadata after the last reply. The
provider lends the Sim and calls the requested type-specific encoder.
The detached delta owns the resulting loans until commit or release.

`gc_archives_scan` chooses old attempts in order. K selects sparse and
additional blobs, patches references, and requests the mandatory root
write after any required delta write. A failed write moves the tracker
to uncertain state. The host performs Store operations and retains the
pinned roots, payloads and native error values.

### Snapshot and worker

`gc_archives_freezing` selects enumeration or adoption of explicit
bundles. Each visited bundle is copied into its assigned loan by K.
The save provider supplies the uncompressed bytes on request. On open,
K selects plain load, a sequence of Content additions, or the caller's
builder followed by load. The caller implements the game and builder.
`gc_frozen_snapshot_to_save_bytes` and the adapter share
`gc_compact_save` as the compaction body.

`gc_archives_effect` consumes the result of each worker operation. K
orders get, transform and put or drop. On refusal it returns the first
failure without dispatching the remaining operations. A compression
failure maps to Unavailable. The host holds the caller's move-only
callback by slot, invokes it once on request and performs native thread,
lock and condition variable operations.

Root and delta loans use the layouts documented in format.lsrk. The
parser returns a validated index tied to its source. Use it only with
that source and its matching tape. The reader adapter provides the
durable Store calls, concatenates their responses and lends scratch.

The benchmark compacts Drift at tick 10, with default args, seed 42 and
default identity. Freeze once, compare both complete outputs, then time
nine alternating pairs of 1,000 compactions, including buffer allocation
and disposal. Linux peak RSS covers both implementations in one process.
