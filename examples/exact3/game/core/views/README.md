# Game core views

The table follows the shared index. Some entries are specialized to closed games.
See [coverage.csv](coverage.csv) for implemented scope. The ledger uses
the brief's physical line counts, which exclude the trailing empty line
counted by the parent index.

| Owner | State and publication |
|---|---|
| Host | View lifetime and id. Lends storage to K, supplies geometry, anchors and game hooks. No view facts enter a save. |
| View | GcView owns geometry, anchor table, rig slot, cached shot, camera pair and overlay root. GcViewTick borrows the view for a run. A finished shot survives an interrupted overlay comparison per view_machine. Retry replaces the overlay from the beginning. |
| Sidecar | GcKeptView owns an independent rig snapshot, configuration, publication and step clocks. Transfer checks source boundary and equal saves. Restore checks identity and time before replacing the live sidecar. |
| History | Owns tick, lifetime, presentation generation, poison, read loans and saves. Around schedules calls to history, the view and host hooks. |
| Frames and looks | Own world presentation staging, comparison, ordered row changes, dependency rollback and release. View owns its separate overlay. Present proof runs on a detached snapshot. |
| Audit | Borrows column statistics and emits findings in column order. High amplification precedes sparsity within a column. |

## Interface

| Rust item | K entry | Group | Source |
|---|---|---|---|
| function `Sim::advance_around` | `gc_sim_advance_around` | views | src/around.rs#14 |
| function `Sim::copy_audit` | `gc_sim_copy_audit` | views | src/sim/presentation.rs#5 |
| function `Sim::present` | `gc_sim_present` | views | src/sim/presentation.rs#41 |
| function `Sim::present_all` | `gc_sim_present_all` | views | src/sim/presentation.rs#71 |
| function `Sim::view` | `gc_sim_view` | views | src/sim/presentation.rs#114 |
| function `Sim::prepare_view` | `gc_sim_prepare_view` | views | src/sim/presentation.rs#121 |
| function `Sim::presented` (debug) | `gc_sim_presented` | views | src/sim/presentation.rs#154 |
| function `Sim::looks` | `gc_sim_looks` | views | src/sim/presentation.rs#148 |
| struct `Size` (width, height) · impl Clone, Copy, Debug, Default, PartialEq, StructuralPartialEq, TrivialClone | `GcSize` | views | src/view.rs#17 |
| struct `Rect` (x, y, width, height) · impl Clone, Copy, Debug, Default, PartialEq, StructuralPartialEq, TrivialClone | `GcRect` | views | src/view.rs#24 |
| struct `Insets` (top, right, bottom, left) · impl Clone, Copy, Debug, Default, PartialEq, StructuralPartialEq, TrivialClone | `GcInsets` | views | src/view.rs#33 |
| enum `Lens` &nbsp; Orthographic (height, shift), Perspective (fov_y, near, shift) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq, TrivialClone | `GcLens` | views | src/view.rs#58 |
| function `Lens::orthographic` | `gc_lens_orthographic` | views | src/view.rs#70 |
| function `Lens::perspective` | `gc_lens_perspective` | views | src/view.rs#79 |
| function `Lens::with_shift` | `gc_lens_with_shift` | views | src/view.rs#87 |
| function `Lens::validate` | `gc_lens_validate` | views | src/view.rs#100 |
| function `Lens::shift` | `gc_lens_shift` | views | src/view.rs#132 |
| struct `Camera` (pose, lens) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq, TrivialClone | `GcCamera` | views | src/view.rs#159 |
| function `Camera::new` | `gc_camera_new` | views | src/view.rs#166 |
| struct `RigTick` (tick, size, safe, settings) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq, TrivialClone | `GcRigTick` | views | src/view.rs#175 |
| function `RigTick::new` | `gc_rig_tick_new` | views | src/view.rs#184 |
| struct `Shot` (camera, cut, moving) · impl Clone, Copy, Debug, PartialEq, StructuralPartialEq, TrivialClone | `GcShot` | views | src/view.rs#197 |
| function `Shot::new` | `gc_shot_new` | views | src/view.rs#207 |
| trait `Rig` | `GcRig (specialize)` | views | src/view.rs#228 |
| function `Rig::step` | `gc_rig_step` | views | src/view.rs#230 |
| function `Rig::reframe` | `gc_rig_reframe` | views | src/view.rs#234 |
| function `Rig::reframe_shot` | `gc_rig_reframe_shot` | views | src/view.rs#239 |
| function `Rig::cut` | `gc_rig_cut` | views | src/view.rs#246 |
| function `Rig::clone_rig` | `gc_rig_clone_rig` | views | src/view.rs#248 |
| struct `KeptView` · impl Clone, Default | `GcKeptView` | views | src/view.rs#332 |
| function `KeptView::transfer` | `gc_kept_view_transfer` | views | src/view.rs#352 |
| struct `ViewId` (0) · impl Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd, StructuralPartialEq, TrivialClone | `GcViewId` | views | src/view.rs#381 |
| struct `View` · impl Default | `GcView` | views | src/view.rs#386 |
| function `View::lit` | `gc_view_lit` | views | src/view.rs#408 |
| function `View::linear_scene` | `gc_view_linear_scene` | views | src/view.rs#418 |
| function `View::check_scene` | `gc_view_check_scene` | views | src/view.rs#424 |
| function `View::new` | `gc_view_new` | views | src/view.rs#431 |
| function `View::id` | `gc_view_id` | views | src/view.rs#445 |
| function `View::resize` | `gc_view_resize` | views | src/view.rs#451 |
| function `View::size_pixels` | `gc_view_size_pixels` | views | src/view.rs#458 |
| function `View::scale` | `gc_view_scale` | views | src/view.rs#464 |
| function `View::with_safe_area` | `gc_view_with_safe_area` | views | src/view.rs#468 |
| function `View::safe_area` | `gc_view_safe_area` | views | src/view.rs#474 |
| function `View::set_safe_area` | `gc_view_set_safe_area` | views | src/view.rs#479 |
| function `View::with_anchor` | `gc_view_with_anchor` | views | src/view.rs#484 |
| function `View::looks` | `gc_view_looks` | views | src/view.rs#491 |
| function `View::camera` | `gc_view_camera` | views | src/view.rs#496 |
| function `View::keep` | `gc_view_keep` | views | src/view.rs#505 |
| function `View::put_back` | `gc_view_put_back` | views | src/view.rs#517 |
| function `View::rig_moving` | `gc_view_rig_moving` | views | src/view.rs#551 |
| function `View::presentation_generation` | `gc_view_presentation_generation` | views | src/view.rs#556 |
| function `View::cut_rig` | `gc_view_cut_rig` | views | src/view.rs#560 |
| struct `ViewReport` (added, changed, removed, kept) · impl Clone, Copy, Debug, Default, Eq, PartialEq, StructuralPartialEq, TrivialClone | `GcViewReport` | views | src/view.rs#744 |
| struct `ViewTick` | `GcViewTick` | views | src/view.rs#754 |
| function `ViewTick::size_points` | `gc_view_tick_size_points` | views | src/view.rs#767 |
| function `ViewTick::size_pixels` | `gc_view_tick_size_pixels` | views | src/view.rs#772 |
| function `ViewTick::scale` | `gc_view_tick_scale` | views | src/view.rs#777 |
| function `ViewTick::safe_area` | `gc_view_tick_safe_area` | views | src/view.rs#781 |
| function `ViewTick::anchor` | `gc_view_tick_anchor` | views | src/view.rs#786 |
| function `ViewTick::look` | `gc_view_tick_look` | views | src/view.rs#795 |
| function `ViewTick::instance` | `gc_view_tick_instance` | views | src/view.rs#800 |
| function `ViewTick::ordered_instance` | `gc_view_tick_ordered_instance` | views | src/view.rs#807 |
| function `ViewTick::rig` | `gc_view_tick_rig` | views | src/view.rs#816 |
| function `ViewTick::clear_rig` | `gc_view_tick_clear_rig` | views | src/view.rs#835 |
| function `ViewTick::cut_camera` | `gc_view_tick_cut_camera` | views | src/view.rs#841 |
| function `ViewTick::camera` | `gc_view_tick_camera` | views | src/view.rs#845 |

## Build and evidence

Run from this directory with the toolchain environment described in
PORTING.md. Provide LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE. The last points at the Exact3 root.
The check reads KPORT's compiler-pin or a full revision in K_PIN,
LASER_PIN or COMPILER_PIN. Supplied revisions must agree. It verifies
the binding headers and hashes the compiler and Lean checker at both
ends of the run. The Rust revision comes from exact3-pin or EXACT3_PIN.
Use the pinned Rust toolchain, Python 3.9 or later and Node. The Rust checks read the
Bun pin from the supplied tree's package.json. Set BUN explicitly
or use the versioned installation described in game/GUIDE.md or PATH.
With the wasm32-unknown-unknown standard library installed, the check
also builds the original and adapted Lens validators for wasm32 with
debug assertions on and off. Node compares the caught panic messages.
The receipt records a missing Rust target explicitly. The K wasm
checks are unconditional.
The workspace pin module rejects an old Bun before compilation. Each command prints
a fresh output directory under CARGO_TARGET_DIR. Receipts, benchmark
data and recordings stay in that directory.

| Command | Work |
|---|---|
| `./check.sh build` | Assemble the standalone library without Rust. Verify both targets, emit a native static library, its Rust binding and freestanding wasm. Build the six native owners. |
| `./check.sh replay` | Build, harvest the pinned Rust cases, compare with oracle/vectors and run all checks on native, sanitized native, Pilot and wasm. |
| `./check.sh adapter` | Build and run the unchanged core and camera suites against the combined native library. Require a baseline, one failed bypass per tracked entry and a native trace for every render case. |
| `./check.sh` | Run both replay and adapter, then write evidence.json. |
| `./check.sh bench` | Record seven alternating pairs of two million pixel conversions with matching checksums and process peak RSS in bench.csv. |

Cargo uses offline locked builds. The check projects the two roots
and their dependency graph in a scratch copy. It retains both roots'
development dependencies and the original lock versions and checksums.
This keeps unrelated native platform packages out of offline resolution. The recorder links release Rust. Integration
uses the default test profile to include development proof and fault
tests. The generated library is optimized in both. The adapter checks
test sources byte for byte against the reference. Use `./check.sh record` to produce
a candidate vectors file in scratch. Review any changes before copying
data into the checkout. The default check compares the recording with
oracle/vectors and never rewrites it.

The harness outside oracle/adapter has 6,803 physical lines in
oracle/ (2,814 driver and recorder lines, 2,274 K test lines and
1,715 data lines). The adapter directory adds 3,214 lines including
the probes and site contract. The top-level check.sh adds 44 lines.
These counts use wc -l on tracked files. All are excluded from port
coverage.

The production order is [join](join) after the shared declarations and
providers in [deps](deps) and the frame decision in History and revision decision in Frames. The parent
join already includes the providers. Do not concatenate the standalone
prelude twice. The [audit response](AUDIT-RESPONSE.md) lists the controls for
the independent review and the checks that exercise each one.

## Ownership in the two builds

The portable join owns geometry and anchor admission, the rig slot
and snapshot, key comparison, lens checks, predecessor, cuts,
configuration, per-tick cache and immutable overlay rows. A caller
lends six u32 words per anchor plus the name bytes. Use a single
revision issuer per session. A loaded view has a new history stamp.
For the optional presentation generation read GcViewsGeneration's
present flag and value. A rig implementation selects a nonzero
kind and fits its state into the four motion words for these games.
The request selects no step, step, hold or reframe. After the game
computes its candidate in K, gc_rig_step or gc_rig_reframe_shot
validates and publishes it. A caller must drain the provider's
retirements after publish or cancel and again on recovery before begin.
For an overlay retain the same edit and index loans from declare to
apply. Reserve two u32 index words per declared row. Reserve an edit
for every declaration and departure. Keep the keys stable for all
committed rows and their change-log entries.

The integrated archive combines the same Views sources with the
unmodified Tree, Pose and World APIs, including both World dense
programs. K owns the advance scheduler, including hook refusal,
clock rereads, pause injection,
reader masks and last-pair selection. Lend five zero u64 words per
advance. Dispatch one effect at a time through Done. History provides
the effective count after initial attachment. The archive also owns
ordered audit findings, proof order, mismatch name formatting and the
view callback sequence. It checks lenses, computes pixels and safe
extents, stores and finds anchors, compares saved bytes and decides
capability, kept boundary, rig installation, attachment, projection,
display, predecessor, ordinal advancement and overlay recovery.
Rust formats the original messages selected by K status codes.
The live sidecar holds generated GcViewsTimeline and GcViewsKey
records. K updates the configuration, step and publication clocks,
motion, pending cut, collapse and cache state. gc_views_live_project
stages updates on copies of the clock and key so a failed producer
does not publish the new key. The cache uses GcRigTick with the
geometry and five settings plus scale, revision and a GcAnchorRevision
token issued by the same non-rewinding GcViewsIssuer for every view.
The receiving view keeps its own anchor token on put_back. For the
registered Counter and InsetRig variants [the slot](../shared/rigslot.lsrk)
owns the position, projection key and completed shot. A separate probe
binds the original type definitions and exposes only their typed fields
and observers. The private Rust tests and arbitrary Rig implementations
continue to invoke their game callbacks. The save comparison
takes 64 KiB loans, including the unequal tail. Each audit accepts
the full 64-bit counts in ColumnStats. The integrated gc_views_advice
edits a GcViewsAdvice cursor over a Slice[GcViewsColumn]. K emits
the numeric payload and source index, retaining the second finding
for a double hit. Rust borrows the component name and constructs the
public enum. gc_views_present_next advances GcViewsProof through
clone, repack, storage verification, breaks, live presentation and
proof. gc_views_visit_next stores the step decision in GcViewsVisit.
The portable batch API gc_views_findings returns
0xffffffff for invalid input or output storage and 0xfffffffe for
occupancy overflow. Storage validation comes first. The second refusal
applies only when Rust would evaluate occupancy. Neither writes output.
The scalar helper uses 4 and 8 for those two refusals.

Rust lends buffers and stores the live generic views, game objects,
geometry, revision identities and look values in the adapter. It
provides identity comparisons, calls games, handles panics and runs
frame effects against World, Looks and Scopes. The adapter lends up to 256 anchor rows
and 64 KiB of UTF-8 bytes at a time. Individual longer names use
dedicated consecutive pages, split at scalar boundaries. K edits
GcViewsPage and GcViewsAnchorRow. The lookup takes a typed slice
and carries GcViewsScan across pieces. K checks simultaneous ends
and chooses the first matching row. Rust lends Vec backing and
converts the selected coordinates. Only page-local offsets enter the
u32 ABI. There is no adapter serialization.
The portable owner runs in differential replay. A partial source row
at rung 3 covers only the integrated operations above. The debug accessor
gc_sim_presented takes the stale flag and raw revision from Rust's
scope store and uses gc_frames_since to select the reported value.

## Shared look owners

[GcViewsLayer](layer.lsrk), [GcViewsSnapshot](snapshot.lsrk),
[GcViewsScene](scene.lsrk), [GcViewsDirectory](directory.lsrk),
[GcViewsReading](reading.lsrk)
and [GcViewsPending](pending.lsrk) are
separate native sessions. Keep them out of the flat join per the
[Core plan](../PLAN.md). They import the lead's providers directly.
For the sibling tests [graph.sh](oracle/graph.sh) stages the original
provider files unchanged in scratch. For native sessions the compiler
requires an entry with all executable bodies. [owners.py](oracle/owners.py)
uses Core's shared.internal projection in import order to build this
entry and its generated Rust binding. No entry redeclares a look
record. The standalone library keeps the earlier immutable-token
operations for consumers of the portable join.

### Session look rows and pending presentation breaks

[ViewTick](oracle/adapter/visit.rs) borrows the active directory
from LookRows. [The conversion](oracle/adapter/directory.rs)
gives each concrete Rust TypeId a local token, reserving zero for
missing types. K owns key spelling, ordering, typed lookup and
probe counts. The registered Style projects to one u32 word. A
value of u32::MAX is valid. The refusal sentinel is u64::MAX and
is checked before narrowing. Other values use the index of the
host's immutable typed projection. The original source rows feed
Frames' change recording. Cloning and editing an input creates a
new loan on demand. Live and detached presentation share the same
directory. Games without a loan still read their static bake.

[PendingBreaks](oracle/adapter/pending.rs) binds a single K owner
to the world. The owner holds the ordered notifications and the
index formerly stored on Epochs. Tree forwards live entities after
hierarchy propagation. It still has its own queue of unfiltered
requests. A preview uses gc_breaks_copy with take false. The detached
proof retains its copy while the live pass consumes the list at
publication. A failed transfer preserves the live list. On restore
the world gets a new directory. The native adapter projects Entity
arrays and retains the unindexed append used by the duplicate test.

### Scene registration

The [resize binding](oracle/adapter/resize.rs) compiles the original
view_resize.rs in a probe module so it can name the private Overlay
constructor. In the native probe a local Sim constructor registers
the view and presentation bindings on the real simulation. The
reference probe uses the original Game callbacks. Both run the
original check with resize and reconstruction, then run a live
presentation, a proof and three resizes. The assertions cover the
numeric zero key, value, identity pose and raw lens height bits.
The normal Cargo target runs the same test file without the extra
registration. It uses the original producer and K overlay machinery.

The view callback passes anchor presence and the two f32 words to
gc_calls_view under tag 4. A per-view GcResizeView keeps the previous
state on refusal. On success the Rust converter supplies the game's
typed constructor and projects the identity camera at the returned
height. Both presentation passes use gc_calls_present under the same
tag. This Scene has no world declarations. The registered callback
does not run setup or tick with tag 4. Arbitrary games still supply
their own executable bodies. See [the requests](NOTES.md).

### View::apply

Each view owns a session with its own value pool, physical slots,
retained declarations, serial stamps and two declaration orders.
Entity owners borrow the birth of their projected RowKey. For
instances, the adapter lends the complete Key::write encoding to
[pieces](../shared/pieces.lsrk), including the channel and ordinal.
A single mutable header counts the claims of the immutable key. Rust
supplies pages of 4,095 or 4,096 bytes. The K comparison cursor can
cross a boundary on just one side. After matching the complete key
and look, repeated declarations retain their previous header. The
layer indexes a fixed-width handle for that claim and retains the
original birth until removal. Rust callers borrowing a byte slice
get a lazy contiguous projection from gc_pieces_read. Run, the byte
writer and the borrowed Rust index remain live.

[The read owner](reading.lsrk) stages the camera words and sorted
overlay rows on one read ticket after a completed publication. It
transfers the original nonzero birth even on a removal. The K root
seals the log or produces a restart from the live rows. K returns
typed current and previous words and notice kinds before the ticket
finishes and all claims retire. A guard cancels interrupted reads.
The renderer owner and ordinal decoder still take one contiguous
key per loan. The private read session resets on attachment and
put_back. See [the provider requests](NOTES.md) for the external
renderer and open producer requirements.

Call put once per declaration in order. A successful call returns
5 for insertion, 6 for equality and 7 for replacement. It supplies
the projected word and birth. gc_decl_prepare checks the hint and
performs gc_look_same with the old value first, including on equal
bits for a custom rule. gc_decl_publish moves the claims. Only after
publication does gc_decl_clear retire the displaced value. On a
cleanup failure the owner retains the pending declaration. Call
drain with its original behavior before continuing. Comparison
and destructor latches are independent. The camera has already
committed when application starts.

Call finish with the same serial and capacity for the old order.
On success it returns the four report counts and old ordinals to
unlink. The owner releases both boxes of each departure. If cleanup
interrupts the pass, retry with the same serial and removal buffer.
The owner resumes at the pending row. On an open comparison panic
the next live visit resets the unfinished layer and Rust projection
while retaining the completed shot.

The integrated closed producers are [Token](oracle/adapter/token.rs)
and the explicitly bound resize Overlay. Both have reversible u32
projections. After publication the read method uses gc_look_typed
against the view's own pool. Status 0 means absence and status 2
reports an empty committed value. A prior value is visible only
when its claim exists and the change serial is current. The Rust
converter reconstructs the public references from these words.
Other game types take the open path. The game performs its original
equality and clone operations. K stores a revision for an opaque
value, retains the slot and produces the report. Rust maintains
the RowKey index, concrete references, restart log and change
projection required by the borrowed Looks API. It cannot infer
a scalar codec from a generic Look, even for a private tuple struct.

### Sim::present_all

The proof owner receives occupied scalar current and previous boxes
in storage order. Each acquire fills a source claim and uses the
shared gc_box_clone to retain a distinct proof claim. Its returned
word constructs the public Rust projection. retire clears boxes in
reverse order through gc_box_clear. On a failed clone, even the last
source is unwound. On an interrupted destructor the emptied box has
already left the pending stack. The Rust guard ensures retirement on
return, mismatch or unwind.

The scratch adapter [borrow.py](oracle/adapter/borrow.py) projects the
existing Indexed layout, preserving its holes and free list while
calling the converter for occupied rows. The live Rust adapter uses
plain scalar lifetimes. Brittle, Fragile and Allocated cleanup and
Touchy comparison are exercised by the imported K tests. General
producer values still need their own clone, comparison and release
operations.

[The snapshot owner](snapshot.lsrk) imports the shared proof root
and [segmented capture](../shared/scopeloans.lsrk). It pins both
current and previous claims of registered scalar rows. Four inputs
advance independently in pages of at most 64 complete records. Rows
have ten words, dependencies four, pending breaks one and group
turns two. The adapter lends thirteen words for the K stream header
across owner sessions. It clears the input buffers after each append.
Only the sealed stream returns records, projected look values,
absent settings and zero faults. On cancellation and success the
guard drops the stream, retires the captured pages in reverse order,
then releases the projection boxes. A 137-row probe spans three
pages and changes the same looks repeatedly.
On success the original live report is returned. The proof report
is private. A failure during either run retires the captured claims
without releasing the live store.

[The comparison](difference.lsrk) uses gc_looks_first_unlike in
stream order on row pairs, log entries and the final serial, reset
and break data. Keys compare by owner and canonical bytes. The
adapter resolves the registered type to immutable words. K asks
for current values after the key and change serial match, then
previous values only if visible at the respective serials. Open
values use the producer's equality callback. The driver lends
its original typed layout, performs publication and executes game
callbacks. See [the provider requests](NOTES.md).

## What the gates observe

The byte differential seeds one million cases per operation for anchor
admission and lookup, save equality, ordered instance keys, ordinal decoding, proof
row comparison and proof names. It checks both anchor layouts, success, refusal and output
bytes. One million generated inputs each also exercise safe extents,
pixels, lens fields and repeated live projection. The oracle links
the original View::size_pixels and Lens::with_shift, and extracts
the private rig_tick verbatim on its two input fields. The generator
rotates both zero signs, both infinities, NaNs, signed subnormals and arbitrary words
through each float input. The separate import graph builds the same
anchor logic against the shared GcRect provider on both targets.
The checks compare non-NaN float results bit for bit, including
signed zeros and infinities. They compare NaNs by class. In particular, storing
anchor coordinates through f32_to_bits canonicalizes NaNs to
`0x7fc00000` on this compiler. Rust can retain the original sign and
payload. A round trip through K does not preserve those bits. The missing camera
word in a trace is an option sentinel, never a computed NaN.

One million proof row cases include distinct owner allocations,
different namespaces, equal and unequal canonical byte tails,
changes at zero and both hidden and visible previous values.
These compare the K request sequence with Rust owner and value
equality, including the absence of a request for a hidden value.

The generated game compares 1,024 frames with the unmodified crate.
Two views interleave additions, substitutions, reuse, reordering and
removal. Every frame also runs present_all. The trace compares reports,
serials, owners, present and previous values and the seven shared
fields of the live report on proof success. It also checks the
absence of a debug-only outside read for this game. A second
session on every frame varies the number of unpresented ticks,
teleports, held values and presentation mode. The comparison
includes ordered break notifications, both Style projections,
changed counts and scope reruns.
The check suppresses each adapter entry separately. It also changes
each result after the native operation returns, preserving edits to
the cursor or session.

The [owner and join contract](oracle/adapter/sites.tsv) and
[shared exports](oracle/adapter/shared.tsv) pin each expected
entry and its number of call sites per file. The baseline uses Rust
caller locations to require a successful native return from every
site. It checks both safe extents and all three visit calls separately.
The skip processes disable recording and suppress one entry apiece.
Five more skips cover each repeated site on its own, leaving the other
calls to that same binding active.
A skip must fail a behavioral assertion or produce an unexpected panic.
Only registered call sites are faulted. Direct binding assertions
run in the baseline alone. The stock source of each provider is
checked against its required entry before compilation. A separate
Cargo build keeps the native pixel call and returns the original Rust
expression. Its probe must pass at mask zero and then expose the
discarded answer by accepting a pixel skip. The check restores
the source, rebuilds and requires that same skip to fail.
See the [audit response](AUDIT-RESPONSE.md) for the observed results. No instrumentation
is enabled during the unmodified suites. A separate driver then runs
each render body in its own process with recording on. The receipt
matches these names to the passed Cargo cases and lists the calls by
case. The world-only render cases depend on Tree propagation. No Tree
implementation row belongs to Views.

For mutation checks, set TMPDIR to an empty scratch directory and run
`source oracle/around_mutate.sh` for the advance implementation or
`source oracle/mutate.sh view.lsrk` for the optional broader sample.
[Per-file pins](oracle/mutation-pins.tsv) distinguish retained samples
from new sweeps. [The input table](oracle/mutation-inputs.tsv)
identifies the commit of each recorded sample. For an older sweep
the inputs were reconstructed at that commit. The combined SHA-256
covers the ASCII compiler pin without a newline, the joined test
program, the raw vector bytes and the imported siblings in that
order. Each sibling contributes its filename, a zero byte and the
binary SHA-256 digest of its contents, sorted by filename. The regular check also refuses named faults on all four execution
paths. See [research.md](research.md) for counts and remaining limits.
