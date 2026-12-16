# Presentation frames

The [group plan](../PLAN.md) sets the interface. This is the intended
mapping. [Coverage](coverage.csv) records the implemented subset. Names
in the first column are Rust items in game/core/src/present.

| Rust | K | State and lifetime |
| --- | --- | --- |
| Settings | GcSettings | Supplied by views. A successful frame keeps the last settings. |
| PresentReport | GcPresentReport | Frame accumulates deltas, reruns and the first outside change. |
| PresentMismatch, Display | GcPresentMismatch, gc_frames_mismatch | Proof owns the differing owner and diagnostic name. |
| PresentSeed, Sim::seed_present | GcPresentSeed, gc_sim_seed_present | Development fault bits belong to Scopes. |
| Key, PresentFault, PresentWork | Store protocol, gc_frames_fault, gc_frames_report | The shared meter reads and resets the fifteen presentation fields. The linked Cell retains the count image. |
| Instance, Instance::look | GcInstance, gc_instance_look | Run lends a canonical key and stages replacement by look id. |
| GlobalOut, GlobalOut::look | GcGlobalOut, gc_global_out_look | Run stages publication in the reserved namespace. |
| GlobalOut::instance, GlobalOut::resource | gc_global_out_instance, gc_global_out_resource | Run owns key bytes. Reads records the resource loan. |
| Out, Out::instance, Out::resource, Out::look | GcOut, gc_out_instance, gc_out_resource, gc_out_look | Entity generation belongs to World. Run owns its declarations. |
| Present, Present::each, Present::each_always, Present::global | GcPresent, gc_present_each, gc_present_each_always, gc_present_global | Driver owns the ordered turn cursor. Each group owns membership, reverse readers and staging slots. |
| Read::shared_fold | gc_frames_fold_step and gc_read_shared_fold | One opaque Copy slot per returned function. K requests a column record on every call, even on a hit. |
| PendingBreaks::push | GcFrameNotifications.update | Epochs keeps the K directory and lends an ordinal for the World vector. |
| change_reads | gc_frames_change_own and gc_frames_change_other | K updates column, kind and resource counts on the live slices. |
| Recorder, Dependencies | gc_frames_acquire, gc_frames_stop, gc_frames_external | A private frame pins the stopped banks until capture. |
| LookRows | gc_frames_held | Read both directories while emitting new and changed keys before removals. |
| Projection | gc_frames_project and gc_frames_resolve | A private directory pins the original names and resolves sets from the committed Looks slots. |
| Scopes, Wake, wake_due | GcFrameUsers.load and select, gc_frames_outside_due | Each group commits a sorted reader projection and an installed Wake index. Outside lends its minimum. |
| ScopeTable | GcFramePages.change, locate, pages, reserve, compact, retained | K owns placement, active order and removal budget. The host lends metadata and owns typed allocations. |
| Run declarations | GcFrameRun.prepare, declare, retire | The Run owns the declaration order, payload pool, birth cookies and AVL links. |
| Owner::Instance comparison | gc_frames_piece and gc_frames_pair | Pinned byte pages supply the cursor. The published fallback compares a contiguous pair. |
| Run::new, set, instance, ordered_instance | gc_frames_prepare, gc_frames_stage, gc_out_instance, gc_frames_ordered | Scratch remains private until preparation succeeds. |
| Scopes::work, reset, inject, seed, since, each_staged | gc_frames_work, gc_frames_reset, gc_frames_inject, gc_sim_seed_present, gc_frames_since, gc_frames_changed | Development counters and staged rows belong to the frame. |
| driver::present, judge_publish, cleanup | gc_frames_begin, gc_frames_publish, gc_frames_cleanup and gc_frames_retire | Commit rows, reads, deadlines and breaks together. Advance retirement before releasing a value. |

## Implemented boundary

The transaction works for games that represent a value by one immutable
u64, use an entity or a canonical byte span as owner and pass read marks
as triples. K chooses the target order, validates the sequence of calls,
records dependencies, rejects conflicting owners and publishes the new
scope bank only after Looks accepts the batch. K interns and retires
the values and owns the abort and retry path. [NOTES.md](NOTES.md)
specifies the session loans.

The general shared fold is a K request machine. It decides when to
record a column, visit the query, apply the operation to another row,
reuse a result, publish, or report reentrant initialization. The Rust
interface lends a slot of the exact Copy type, performs the requested
read and calls the game's supplied function. No stored borrow crosses
the ABI. Each invocation has a fresh cursor. An unwind before the
publish request leaves that invocation unpublished. For Source(u32)
the K implementation also supplies its own checked sum and recorder.
The sum's overflow refusal belongs to this specialization. Generic
callers get their operation's own overflow and panic behavior.

The table describes the destination interface. The full proof,
PresentMismatch diagnostic, live counter backing, erased publication values,
typed query and callback dispatch, and general Key and Look storage
still use Rust. The K resource methods record slots. They do not
construct Rust resource guards. The caller supplies membership and
changed marks. The K table currently scans the relation and cannot
reproduce the sparse index costs or allocation guarantees.

The scratch adapter calls the exported K selectors in each of the six
Rust implementation files and replaces the whole shared-fold body, dependency
edit planning in both judge_publish and judge_publish_retained, target
ordering, deduplication and selection of the next cleanup action.
It also forwards the diagnostic snapshot and reset to gc_frames_report.
This materializes a temporary meter from the wire fields. The Rust host
continues to accumulate individual increments between calls.
The Rust driver still runs the game and manages its heterogeneous values.
The separate vector replay drives the K transaction through publication.
A six-frame release game requires an observed K completion on the
retained path. Its stable instance changes its deadline from tick 2 to
tick 4. The old deadline no longer wakes the scope.
The test-only sparse directory and single-reader spare index in oracle/
exercise private inputs. The general session still needs typed Store
ownership and reclamation.

## Retained immutable rows

For a run whose keys stayed in order, `gc_frames_warm` checks the saved
slot and birth, skips equal tokens and writes one Looks edit for each
change. `gc_frames_refresh` publishes that batch through the shared
Looks implementation. The fast path requires increasing physical slots
and unchanged owners. A stale hint or a different order requests the
general path. See [the loan contract](NOTES.md).

The [original warm vectors](oracle/warm.txt) describe the unseeded
work bounds. Four execution paths check tiles of up to 32 descriptors.
The [full loan](oracle/warm_full.lsrk) stages values in a shared Look
pool and supplies real tokens to the refresh hints. K returns new
claims on failure and consumes the retirement stream on success.
The native Rust driver lends scratch space for up to 64,000 rows.

## Typed game replays

The [staging path](staging.lsrk) runs the shared Field setup, tick and
presentation callbacks against a fixed prefix. It gates the previous
value on the changed bit. For other games it appends arrivals and probes
retained slots using shared declarations, owner ids and births. The
[batch path](batch.lsrk) reserves before publishing and resumes release
at the first outstanding claim. The [Field game](field.lsrk) uses the
same staging path on successive ticks. The full command runs the original
two sizes, three faults and 120-step measurement. A native observer
counts allocator calls around presentation and measures elapsed time.
The plain library, instrumented executable, sanitizer build and wasm32
must agree on the report, read count and fresh vector flag. Pilot runs
the small controls. The receipt includes both sets of 100 timing samples.
See [the measurements](research.md#shared-look-operations).

The [owner comparison](pair.lsrk) uses the complete namespace and
index and the writer's exact byte slices. The linked adapter calls it
when checking two adjacent instance declarations from different groups.
The closed store keeps live and staged instance claims across turns.
A cancelled reservation releases its incoming claim. After publication
the old claim can be released, which can move the byte storage. The
linked Rust Looks table still exposes its own Rc key across callbacks.
The [owner generator](oracle/owners.rs) compares one million pairs with
Rust and exercises cancellation, relocation and pool limits.

The [preparation game](copies.lsrk) owns copies, retirement and retry
after failure. The [machine game](machine.lsrk) owns the comparison
and copy lifetimes for its four routes. It shares the linked
[cleanup scheduler](cleanup.lsrk). The [instance game](instances.lsrk)
owns paired Changed and Kept rows, a spare owner index, batched
arrivals and publication writes, including the private fault settings.
[Reader lookup](readers.lsrk) visits a sorted resource range.
[Declaration lookup](declarations.lsrk) keeps first declaration order
and switches from backward search to an open-addressed index once
84 rows are live.

The games import records from their defining modules and pass borrowed
arenas within an invocation. The check copies the shared provider sources unchanged into scratch
for sibling imports. Their scalar test entry points build as
separate programs. Only the cleanup scheduler is also in the core join.
Their observations establish replay for the stated game inputs.
General registered Look operations, persistent mixed-owner maps and a
pinned World mark cursor remain outside these implementations.

## Prepared directories and World reads

The [Fragile replay](copies.lsrk) reserves the inactive directory
before preparation. A failed clone or deadline cancels the epoch.
A release that panics after the serial advances leaves the new bank
published. The [scope directory](declarations.lsrk) maps keys to
their declaration positions and versions, preserving encounter order
in the separate staging list. The [snapshot tests](oracle/copies.lsrk)
clone the Looks directory, preserve holes and hidden prior values,
and release claims on failure and retirement.

The [reader replay](readers.lsrk) takes column versions, fetch terms,
a bounded read span and the caller's membership and stamp windows.
The sorted mask selects the effective changed rows. Page and stamp
probes, hits and member visits feed the shared meter. The stock
Disjoint and Outside games supply the acceptance predicates and
discovery counters. The [sparse page check](oracle/table.lsrk)
also checks the full slots counted after shrinking and reset.

These games have fixed producers and explicit page inputs. The
complete game still needs live page selection, the retained observer,
a joint commit of the typed reverse maps and per-run allocation data.
See [requests to the lead](NOTES.md#for-the-lead).

## Recording and publication

The [native owner](pending_owner.lsrk) keeps the shared break tables,
paired leaves and ordered entity rows through consecutive updates.
The adapter supplies the new entity and whether the World vector
is empty. It writes the resulting ordinal in that vector. A proof
or a presentation reader may still borrow the Rust representation.
The [detached attempt](attempt.lsrk) uses gc_breaks_copy for a
non-consuming preview and takes the list only on a successful pass.

The live scope adapter lends three counters per column and a separate
kind and resource slice. Explicit dependency variants supply a tag
and optional slot. Owner masks use the shared recording cursor. The
linked driver asks K whether to abandon, judge or report a missing
turn, then snapshots the epoch of each outside dependency. Rust
still supplies game execution and the original Recorder backing.

The [publication replay](publication.lsrk) consumes a completed
directory of one-word rows. On first install the prior directory is
the sorted bake. It stages a private projection, reserves space for
the ordered edits and resolves sets using the committed slots.
Withdrawals keep their names through removal. The immutable table
of typed values and the World observer are still required for the
general game. See [the six requests](NOTES.md#frame-recorder-and-publication).

## Live declaration and reader directories

The [Run owner](live_run.lsrk) uses the published payload, instance,
owner and runindex operations. Prepare saves the previous declaration
count. Declare returns a slot, a hint validity bit, the used prefix
and the actual index work. A retry compares the previous publication
when it differs from that prefix. [Key loans](run_loans.lsrk) resume
at a u64 position and pin both byte owners through the comparison.
The Run's own interned keys still have u32 lengths and offsets.

The [page owner](live_pages.lsrk) gives each group a sparse table.
The adapter keeps a stable box for each physical page and releases
the boxes selected by compaction. The [reader owner](live_users.lsrk)
keeps the dependency bank and Wake index across unchanged frames.
The host projects the committed map on change. Exact searches use
the whole key with scope last. The Before path charges the first
out-of-range row. Both membership paths use the shared Reads mask.

The [provider replays](oracle/banks/run.py) exercise the raw mark
windows, concrete folds, proof pages and checkpoint pins separately.
A live World still has to lend those stamp windows, closure captures
and typed allocations. The [requests by row](NOTES.md#published-frame-operations-at-2eb275736a)
describe what remains in the adapter.

## Running checks

Source the coordinator environment to supply LASER, LASER_LEAN_CHECK,
K_PIN and the pinned Rust toolchain. Use a shell with Python 3.10 or later, Node, Clang, cc
and Cargo on PATH and the locked dependencies cached. Core's registration
test also needs Bun at least as new as the reference packageManager
pin. The wrapper looks for an executable supplied by BUN, the
game's documented versioned install under HOME and then bun on PATH.
On macOS it selects the active SDK's native linker using xcrun. The
WebAssembly linker is unchanged. From this directory run the following commands with RUST_TREE pointing at the
reference checkout for the second command.

```sh
(unset RUST_TREE && ./check.sh build)
./check.sh
```

The first command verifies and builds the release library and ten
standalone games for native64 and wasm32 using committed sources.
It also runs the session and provider replays. Use `./check.sh banks`
for the nine providers, four changed answers and five pressure builds.
The [provider manifest](oracle/banks/sweeps.json) covers the fixture
inputs, generated graphs and recorded sweeps. Use `./check.sh session`
to run just those replays and their five live fault controls.
The input check verifies the [new samples](oracle/session/sweeps.json). The full command also rebuilds
the Rust vectors, compares generated inputs and runs core and Drift in
a scratch overlay. It prints a fresh directory on the first line and
the completed receipt path on success. CARGO_TARGET_DIR and
LASER_CACHE_DIR are optional. Without them the check uses temporary
storage. Compare the receipt to [the recorded run](evidence.json).
The wrapper leaves the checkout unchanged, including that file.
After merging providers, run `./check.sh inputs` to check the pin and
recompute the library, main, extra, warm, game and adapter digests
without Rust. This command checks the compiler and checker hashes too.
If they changed, run the full check and review its scratch receipt
before replacing the recorded file. The inputs and full commands
also check the [Store sweep hashes](oracle/mutations/seams/store.json).
For a changed implementation or vector, repeat the relevant sweep
as described in [the audit notes](research.md#updated-sweeps).

Use `./check.sh replay` for the main three-arm tests, `./check.sh extra`
for key, clock, turn, break and dependency edits, and `./check.sh folds`
for the fold tests. Use `./check.sh warm` for the retained rows.
For individual games, pass `pair`, `field`, `batch`, `staging`, `copies`,
`cleanup`, `machine`, `readers`, `instances` or `declarations` to `./check.sh`.
Both `readers` and the full command inject a short meter reservation
in scratch. A separate control replaces the refusal with success.
The full command also runs the private storage fixtures and all
replay programs on release wasm32. The adapter
records successful K returns for each binding and fails if a probe
accepts an injected early return. The last step also changes one
successful K output at a time. Every binding must expose that change
to the probe. For each binding a separate control substitutes the
Rust answer for the probe inputs and must fail this check. The
input check covers the adapter sources and the control count.
A separate release game compares
typed cache behavior with stock Rust, including callback failure and
recursive initialization. All compared values here are integral or
byte strings.

Use `./check.sh bench` with RUST_TREE for raw paired timings and peak
resident memory of the combined sorting process. The results describe
only the target-order workload. See [the audit notes](research.md) for
mutation commands and the limits of the implementation.

The Core join includes 804 lines of Frames K. Another 16 modules
contain 1,358 lines of K. The adapter adds 1,396 lines of Rust,
Python and shell. Outside the adapter the oracle contains
4,159 lines of K, 990 of Rust, 1,912 of Python,
47 of JavaScript and 92 of C including the allocator header.
The shell entry has 61 lines. Counts exclude generated bindings,
vectors and upstream fixtures.
