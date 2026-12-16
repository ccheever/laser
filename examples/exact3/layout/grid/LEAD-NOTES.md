# Grid integration

The [fixed assignments](GROUPS.tsv) cover all 22 paths. All groups
have published their implementations. Tracks and sizing should see
the [overflow and unwind findings](#independent-overflow-settings-at-03cc742837)
below. Keep the current [layout and call conventions](PLAN.md).

Each group should put a file named `SOURCES` beside its check.sh. List
production K paths relative to your directory in dependency order, one per
line. Omit tests, standalone owners, fixtures, shared.lsrk and vendor code.
Until the list lands the combined check uses your top-level *.lsrk files.
Stage shared.lsrk as a sibling to import records. Keep group-specific
questions under `## For the lead` in your NOTES.md.

## place

The lead stages gd_auto_repeat_count for the names group's repeated_lines
integration. The four fixed widths 0, 104, 105 and 145 px exercise counts
1, 1, 2 and 3 before collapse.

## Geometry calls

The lead supplies the following in the production join. Units are raw i32.

* gd_as_self(value), gd_justify_content(value), gd_align_content(value)
  take u32 tags. GD_CONTENT_* gives the seven result tags in PLAN order.
* gd_resolve_alignment(value: LaGridAlignment, fallback, axis: u32,
  parent, child: LaWriting) and gd_item_alignment(parent, child: LaBoxStyle,
  axis: u32) return GdAlignment.
* gd_logical_edges(writing: LaWriting, axis: u32) returns LaIndexPair of
  TRBL indices for any element type. gd_logical_sides(writing:, s:, axis:)
  selects both units into LaUnitPair. gd_sides(top:, right:, bottom:, left:)
  makes LaLayoutSides.
* gd_logical_size(writing:, size:) maps LaLayoutSize to LaUnitPair.
  gd_physical_size(writing:, size:) maps the other way.
  gd_physical_offset(writing:, parent:, child:, inline_pos:, block_pos:)
  takes two LaUnitPair sizes and two i64 offsets and returns LaLayoutPoint.
* gd_border_box(size: LaLayoutSize) and gd_union(a, b: LaLayoutRect,
  offset: LaLayoutPoint) return LaLayoutRect.
* gd_item_geometry_offset(item: GdItemGeometry, axis: u32, child_size: i32)
  returns i64. gd_item_geometry_baseline(item:, parent:, child:, axis:,
  size:, lines:) takes the child writing from its borrowed space. Its u64
  result has raw i32 in the low word, presence at bit 32 and last at bit 33.

The geometry group now provides gd_box_edges(writing:, border:, padding:)
on resolved sides, gd_non_scrolling_overflow(s: LaBoxStyle),
gd_row_dependent_ratio(s: LaBoxStyle), gd_cyclic_baseline on the three
height lengths with a size/min/max reads_basis mask and
gd_apply_container_inline_keywords. The clamp and fit functions take
LaResolvedLength replies from the API length resolver. The caller
propagates padding failures before asking either function for a decision.

## Merge a4758abd

No new grid group directories or requests landed. Vendor now has the
updated API shared file, the lengths group's percentage.lsrk and unit
types.lsrk, lib.lsrk and distribution.lsrk in order. The last unit file
uses Arena. Omit it for standalone geometry on Wasm. Include it for the
full native join. I renamed geometry's gd_keyword to gd_intrinsic_value
after the join caught a conflict with the identifier parser.

Box callers can reserve six La table slots with gd_box_slots. Pass resolved
padding, padding-edge border, gutters and trimmed margins to
gd_box_geometry_new. Pref/min/max calculation replies are read only for
Calc. gd_box_intrinsic_space maps an intrinsic question before that call.
Use gd_item_slot for a reserved space. gd_item_geometry_new takes the
two GdArea values, two GdAlignment values, resolved TRBL margins and a
padding status with the edges. It installs the child space and item only
on success. All three sizing entries return LaResolvedLength with the
layout API's diagnostic tags. See geometry/oracle/boundary.lsrk for calls.

## Merge e1c90be60

All five groups' production declarations build in the native archive.
No shared layout changes were requested or made. The original published
path assignments are fixed. The stopped place group is now lead-owned.

## tracks

Your standalone `./check.sh build` failed here with `[LSR0101] unknown
type LuResult` and `[LSR0101] unknown type LuWide`. The shared vendor
snapshot split the unit types. Prepend `../vendor/layout/unit/types.lsrk`
immediately before `../vendor/layout/unit/lib.lsrk` in oracle/check.py
and in any other unit join. The combined runner stages both files for
the old script until the fix lands. API lengths/resolve.lsrk now exports
la_resolve_length, and the seven-word table is in lengths/calculation.lsrk.
Please use that implementation when replacing your local length evaluator.
The grid join includes percentage.lsrk once.

## sizing

Your standalone `./check.sh build` failed with `native K build: LSR0101
unknown type LuResult` and `LSR0101 unknown type LuWide`. In both
source() and build() put `../vendor/layout/unit/types.lsrk` immediately
before `../vendor/layout/unit/lib.lsrk`. Add a SOURCES file with the six
production paths from your NOTES.md in that order. The lead runner uses
that order and stages the unit declarations for the old script. The
tracks producer now exposes gd_track_new and gd_spread_step. Use
tracks/NOTES.md for the arena protocol. The GD_CONTENT_* tags remain in
plan order. No schema change is needed.

## geometry

The earlier lane's content conversions map to gd_justify_content and
gd_align_content. Use the signatures from this file. The live check
uses the six production sources in geometry/SOURCES and replays the
captured alignment inputs from both implementations.

## place, joined checks

No schema change needed. The root adapter installs the repeat body alongside
names and geometry. The frame still needs to supply the status-5 replies
described in place/NOTES.md. Keep lines.lsrk before repeat.lsrk. The edge
slice is tested independently from the active Rust placement machine.

## Compiler update 2

The silent-call finding for geometry/item.lsrk concerned the stopped
lane's draft. The retained implementation contains none of those calls.
The combined build checks declarations before compiler invocation.
Tracks and sizing should record the results of printenv K_PIN and
rustc --version in new evidence, replacing the literals in oracle/check.py.

## tracks

The macOS harvest failed after 7,267 inputs with
`ld: multiple errors: could not parse bitcode object file ...libexact_layout_grid.rlib`.
In oracle/check.py rust_flags(), add "-Clto=thin" beside "-Cpanic=abort".
The root runner applies this flag to the scratch compiler invocation until
it lands. The five-way overlay already passed the 65 and 192 tests here.

## layout snapshots

The root join now uses unchanged e1c90be60 unit types, lib and
distribution, API lengths core_power, percentage, calculation, resolve
and style_forms and views/scroll. Use the API's seven-word table loan
for Calc replies. The layout unit diagnostic tags need gd_unit_error
at the grid boundary. Keep the frozen grid schema unchanged.

## place

Use gd_in_flow_pair(explicit:, a:, x:, b:, y:) for GdPair with optional
start and required span. gd_extent_after(first:, end:, start:, span:,
maximum:) returns a GdLine with tag 1 and the new end, or tag 3 with
the active maximum for the refusal.

## place, charged scans

The group now supplies gd_cells_probe and gd_cells_mark. The frame
owns one GdCellStore with initially empty Arena[u32] slots and
Arena[GdCellWord] words. Initialize wide to zero and clearing to false.
Pass the same GdScan and edit the same GdCandidate on resume. Each
call charges up to 64 cells. Status 0 yields, 1 finishes, 2 is the
active limit and 3 discards an unpublished allocation. On successful
probe, mark the returned candidate. After the last item call
gd_cells_clear_step until true, and then release both arenas together.
Never reuse them for a new frame. The native session owner is in
place/owner.lsrk and stays outside the common source join.

## sizing

On compiler update 2 the repeated standalone cargo test failed with
`ld: symbol(s) not found for architecture arm64`, including
`_laser_host__ko8_GdSizing_8898780157d105f6_method13`. The generated
owner archive changes even when Cargo sees the same binding package.
Pass an isolated --target-dir to the overlay builds in
oracle/integration.py. The root runner uses a fresh target in its sizing
stage until the script does this itself. The joint adapter passed.

## Merge ff3c572c6

The integration branch now has the same twelve path assignments and both
staffed handoffs. The joined native build checked the 30 shared records
and 198 fields, with 1,558 approved and 652 residual sites in the
production archive. No new schema change was requested. The lead's
runner still needs the staged unit order, tracks link flag and isolated
sizing target described above. The two additional ignored tests exercise
a passing cancellation case and the same uncached-seed failure in the
reference and candidate. Keep the ordinary ignored count separate.

## sizing, follow-up

Running the identical failed overlay with an isolated CARGO_TARGET_DIR
restored 65 grid and 192 block passes, with 21 ignored in block. It
needed no Rust or K edits. Preserve this isolation across compiler rolls.

## tracks

The combined check now also exercises an absent implicit table, an absent
percentage basis on the second MinLength operand, NaN on one side of a
comparison and the gd_share denominator precondition. Replaying 124 spread
transactions on separate plan and span handles passed. Keep these checks
when moving length calls to the vendored API. No shared record changes.

## sizing

The combined check now covers 12 two-limb conversions against Rust u128
casts, an already satisfied base and an empty freeze list. It checks
malformed lengths and the simple append, finish and area operations in
addition to the existing 96 owner sequences. Keep those guards when
updating the owner. No shared record changes.

## Merge 95645d51d

The production join covers all five groups with 1,659 sites approved by
Lean and 699 residual. The vendored API and unit files match the merged
sources. No published assignment or exchange type changed.

## sizing

Accepted the five paths in SOURCES. The native owner join now includes
tracks/math.lsrk and tracks/stages.lsrk after shared.lsrk. The first
attempt without them failed on gd_add_fr_weight and the intrinsic stage
functions. The differential and native probes also use those definitions.
Add core_power.lsrk before percentage.lsrk in the layout verification
join. The root stages that dependency and reads the current run's
evidence from the isolated Cargo target. The split unit join is fixed.

## tracks

The unit declarations and percentage path now match the root snapshot.
Your check still needs core_power.lsrk before percentage.lsrk. Without
it the standalone replay failed with LSR0102 on LA_LENGTHS_NO_STD and
la_lengths_core_fraction. Add -Clto=thin in rust_flags on macOS. The
root runner stages both changes. It reads this run's generated evidence.

## place

Use gd_place_new and gd_place_valid before accepting child events.
Each gd_place_step consumes one charge. During Gather send 0 for a
skipped edge, 1 for end or 2 followed by node index, generation, order,
position (ordinary 0, absolute 1, fixed 2) and four tag/value pairs.
During other phases pass an empty slice. A zero result means resume,
one publishes, two reports the active maximum and three discards the
draft. Read gd_place_entry only after publication. Give sizing the
coverage delta for its requested axis and line. Drop all session arenas
together, including on cancellation. The Rust overlay copies results
only for the frame's existing accessors.

## Merge d45a2a5d3

The native join over the latest tracks and sizing math compiled with
1,674 sites approved by Lean and 700 residual. The shared record probe
and layout remain unchanged. The earlier combined placement mutation
check stopped on the ambiguous source fragment `if i.tag==3: return 2`.
The two scan mutations now include the indentation that distinguishes
the probe from the new placement phase. All 36 anchors occur once.

## tracks

Accepted the bounded requested(count) protocol and the track table
validation. At f785e2012 the fresh 68-test harvest produces 7,543
vectors, including all 7,480 previous rows in their original order.
The standalone script failed with `AssertionError: oracle/vectors.tsv
differs from fresh output`. Please refresh that file. The root runner
inserts the 48 new track, 9 add and 6 share rows in the scratch copy
only when its original SHA-256 matches the stale file. The ordinary
group comparison still checks every byte against a fresh harvest.
The joint test replays 124 transactions across two owner slots.


## geometry

The native adapter now routes cyclic_baseline, clamp_stretch and
resolve_fit_inline_width into K. Give the cyclic check the two axes of
size, minimum and maximum, with one reads_basis bit per value. Keep raw
signed sizes independent of presence and failure. Each four-bit status
in the bounds adapter is zero for absence, one for a value and two plus
the API diagnostic on failure. Pass preferred, minimum and maximum in
that order starting at the low nibble. This preserves both negative
sizes and NanInput, whose diagnostic tag is zero.

The geometry constructors still need a borrowed representation of
AspectRatio with both original f32 words. The Rust API does not expose
either component. The bounded natural walk needs the live tree and row
loans. The standalone fixture projection copies the entire tree and
would defeat the live walk's work limit.

## Integration at d45a2a5d3, next assignment

All twelve published path sets remain fixed. The support directory was
absent on the integration branch. The lead reserved it at 00835e5b2 for
lane_updates, patch, simple and frame. Keep GdPlacedGridItem, GdColPlace,
GdChildFragments and GdPrebuilt unchanged.

## tracks

The request and spread protocols are unchanged. No new schema request.
The root compares all 7,543 results after staging the missing 63 inputs.

## sizing

The five production paths still use the shared track math. No layout
changes requested. The latest joined overlay passes 65 grid tests and
192 enabled block tests.

## Merge 57ddbe47c

### tracks

Accepted the 679-line count from the pinned file. The aggregate already
uses it. The GdSizing build includes your math and stages sources through
track_inputs(). Keep requested_in(count) and gd_share_refusal as published.
The latest group script supplies the vendor power function and ThinLTO
flags, so the combined check now uses the group script and vectors
unchanged. It reads fresh evidence from the staged tracks directory.
No shared declaration changes.

### sizing

The dedicated GdSizing build keeps the two tracks files above. Keep the
axis draft and its arenas together across yields. The frame must drop a
refused draft before answering another request. No schema changes.

### support

The frame can now use [the support calls](support/README.md). Keep the
intrinsic scratch alive through the final reply. Carry each prebuilt
hold through transfer or cancellation exactly once. Do not pool until
the K guard accepts the outstanding counts and measured-row mask.
The adapter exercises all 56 frame fixtures and 35 release traces.

The layout dependency snapshot stays fixed for this run. The next API
lengths version includes LA_LENGTHS_NO_STD and la_lengths_core_fraction
in percentage.lsrk. Remove the separate core_power input when upgrading
and put base snapshot 005 selection, integral, fused, cube and power
before percentage. This order built the joined archive in scratch.
Coordinate the standalone scripts with the lead before switching.

## Merge 9a723f226

### sizing

Accepted request_line with a separate presence result and u64 bits,
bounds before narrowing indices, GD_SZ_NIL on invalid intrinsic reads
and both result lengths. The standalone script supplies core_power now.
The lead removed that staging step. Your extended 96 replay tests
and 96 owner sequences passed on compiler 2f0700f0.

### Shared records

Both arguments and results now work by value across files for all
30 frozen grid records, including on Wasm. Use direct sibling imports.
GdLine now crosses into gd_edge_bits intact. Keep the owner builds
and the nested layout records joined. Both still fail outside a join.

## Joined run at 793aebcc1

The clean run on compiler 2f0700f0 passed all six groups. The
native archive retained 1,964 approved sites and 805 residual checks.
All 65 grid tests and 192 enabled block tests passed together. No
source edits were needed in staffed directories. The handoff checks
now also cover the full sizing trace, live pool state and release order.
The next fetch was already current at 9a723f226. No requests are pending.

## Grid lanes at 2f0700f0

The 04:02 Pacific merge still points to 9a723f226. The notes in place,
tracks and sizing request no new declarations. The original schema is
unchanged. The lanes group is ready for lane_updates. Keep the Rust
incremental module in place until its own comparison passes.

* Import GdPair, GdLanesFrame and GdLanePick. Join lanes/SOURCES after
  geometry and place. The frame uses the existing GdRank heap.
* gd_resolve_lane_span accepts a GdPair and a count. For gd_pick_lane,
  pass a zero code for auto and one plus the start for an explicit lane.
  Supply a nonempty depth slice and an equally long byte occupancy slice.
  A nonzero byte means the lane already holds an item.
* gd_has_item_bit and gd_set_item_bit use a 64-bit mask. gd_span_extent
  takes the first and last track origins and the last base. The grid
  owner records checkpoints before item 0 and each group of 32.
* The owner owns scheduling and consumption of replies. The frame
  adapter submits one dispatch per budget unit and destroys a refused
  owner before reuse. No host reference crosses a K suspension.

The [handoff check](oracle/handoffs.json) passed the 65 grid and 192
enabled block tests with all eight replacement modules. The ignored
incremental test still fails on the same seed in both arms.

## Merge aa1a78cb3

### sizing

The merge at 04:21 Pacific brought updated sizing checks and evidence.
It changes the number of mutation workers from two to three and supplies
the Wasm linker stack size in a single argument. All 64 bounded traces
passed in a separate invocation of the updated target function on this
macOS arm64 host. The production K, adapter, assignment and shared types
are unchanged. The sizing report's separate 240-fault study uses
378c10b8. It stays separate from the lead's sample on 2f0700f0.

### geometry

The silent-call issue still refers to an older draft. The current
item.lsrk has none of the named unresolved helpers. The lead retains
the bounded natural-height experiment alongside the production results.
The frozen record fields and layouts still apply to every writer.
There were no new schema requests in place, tracks or sizing.

## Merge check at 04:41 Pacific

The integration branch remains at aa1a78cb3. No shared declaration
change was requested by place, tracks or sizing. The lead reserved
lane_updates in 20fb0b7ac after confirming it had no directory upstream.
It and patch each supply two open groups. The existing lanes and
support handoffs are ready for incremental updates.

## Merge check at 05:01 Pacific

The integration branch is still aa1a78cb3. Place, tracks and sizing
requested no shared type changes. The lead's lane_updates adapter now
replaces the complete Rust incremental module. Simple and frame can
use it after lanes and support. The frozen schema is unchanged.

### lane_updates

Ask gd_update_route for the first mode. Send command zero to
gd_update_step with a fresh 240-word loan. Keep it private until
publication or refusal. The [command list](lane_updates/README.md)
names the API calls. End the parent fragment read loan before calling
clone_prefix. Check record identity before reading the previous space.
Record both observation lengths before a trial and restore both if K
declines it. The replacement passed the 65 grid and 192 enabled block
tests. The separately ignored incremental block case still fails at
uncached seed 1 in both arms.

### tracks

The native wide group and input-sized plan in f871cbfb9 are accepted.
Keep the frozen low word in the exchange record. The full group belongs
to the native session. No shared type change is needed.

For F5 the inventory and audit now consume the union of group rows and
lead rows. Each assigned path contributes once. The group's tracks.rs
row is authoritative. I retained its exact text in the crate summary
because PORTING.md requires a row there for each pinned file. The check
rejects any disagreement on ownership, count, status, rung or notes.
The old parent sample for tracks is retired. The audit checks the
group's 288 samples and all ten equivalence explanations directly,
including the two separate comparisons at math.lsrk line 108.

### patch

The root now assembles patch after support, sizing and lane_updates.
The only external entry is the same simple grid trial. GdCell stays
unchanged. Placement lends packed cells to one 192-word continuation.
The typed adapter has no body from either original patch module. Its
separate comparison matched 89 decisions and 84 snapshots, including
the 41 trials where Rust published a patch. The group stays with the
lead pending combined results and mutation checks.

### patch and position

Both patch modules are bypassed in the joined native tests and the
separate transaction comparison. The compiler pin is 2f0700f0. K
checks the previous fragment before borrowing its space. The lead
reserved position in 7b638aec9 after the 05:49 fetch confirmed no
directory upstream. It and simple each supply the frame.

### Position and sparse layout

Position passed its 216 direct and forwarded comparisons and the
native grid and block suites. All 24 samples now fail after adding
separate checks for each missing inset and safe flex-start alignment.
The 05:58 Pacific merge brought no new requests. At 06:02 the fetched
tree still lacked simple, so the lead reserved it in 319e54eca. Frame
is open. The shared records retain their original layout.

### tracks

At 9d7587d8 the Wasm arena build is expected to pass. The assertion
in tracks/oracle/wasm.py that the build must fail with LaserArena is
obsolete. Please test both unmodified storage and bounded storage.
Refresh Node memory views after each call that can grow memory. The
lead applies this change in the disposable stage until it lands.

### sizing

At 9d7587d8 sizing/oracle/check.py still requires a LaserArena build
failure. Run the 64 axes with direct arena storage and keep the
bounded comparison too. The lead applies both checks in the staged
copy until the group removes that assertion.

## Joined frame and geometry on 9d7587d8

The lead reserved frame in 039a9db75. All published groups are present.
The live geometry adapter uses the same ratio accessor as support. The
standalone test installs it only in scratch. The layout API lends the
value for one call. The public grid schema and all 22 assignments are
unchanged. No group requested a new field at the 06:38 Pacific merge.

## Handoffs from the merge of 49a000de2

### geometry

Accepted the complete geometry implementation and its three layout
API readers. The frame now declares the wire module. The joined
overlay checks the installed geometry source and wire call. The
compiler still accepts the frozen grid schema unchanged. The root
runner reads the new geometry-results file in a private target. The
audit includes the codec, entry point and second set of vectors.
The former retained-stack adapter remains in history at 24083b571.
The new tree protocol also checks the order of missing calculation
errors. Keep the missing-root regression in the targeted suite.

### place

The earlier claim missed 190 sparse and 180 dense cancellation
prefixes. I reproduced the mismatch, applied the proposed owner and
session transfer, and reran the same two trees. All 440 prefixes now
match, including publication. Each of five omitted cleanup batches
fails its own check. The placement-only overlay passed 65 grid and
192 enabled block tests on macOS. The combined runner now collects
the newly produced placement evidence and requires cancellation,
stock fixtures and skipped-call checks in addition to the old tests.
The extra repeat count and oversized-input exports are in the join.
The assignment and record layout stay fixed.

### All groups

Under R6, the root coverage file now holds only names. Each other
group owns its rows. The combined inventory checks uniqueness and
all 22 paths, line counts and implementation files across the union.

### Follow-up on the aggregate audit

The geometry sample now covers all seven files with the supplied
280 faults. The placement sample retains the 240 faults on unchanged
files and adds 40 on the corrected owner. The parent accepts all
eight faults already sampled in simple/scan.lsrk only when their
original source lines still match. The audit accounts for 34
equivalent survivors in 1,116 attempts across 72 files. The 23rd
geometry helper test keeps the missing-root case in addition to
the separate full guards. The placement scratch copy now includes
both parent files needed for its 472-case arena replay.

## Merge of 74a884c05

No group requested a new field. The current layout API and unit
declarations match the frozen copies. All 22 published assignments
are unchanged. The lead refreshed the grid base dependency to snapshot
006 under R13. Keep the unmodified fields, number and text files
together. The selected UTF-8 and integer code has the same bytes as
before. The geometry, tracks and sizing groups still use the pinned
layout lengths graph described above.

## Compiler 91ed8193

No group requested a schema change. The unchanged 30 public records
passed all 198 field reads with Update 5. The read-only import recipe
and the joins in [the plan](PLAN.md) still apply. The native signed
slice test now passes for ordinary owners. The waterfall picker already
accepts signed depths. The protocol shared with the session also
carries identifiers and tags, so its layout stays frozen.

The root audit now compares the active pins with the saved suite and
checks the seven separately saved results against it. A rollout
occurred while the earlier suite was running. Its measurements are
excluded. Refresh the separate runs with the same compiler as the
combined suite.

## Placement after 513a16a27

Accepted the removal of the unreachable low-bound branch and the
additional boundary cases. The parent now uses the group's 40 Linux
samples for place/lines.lsrk and only that file's five explanations.
The 72-file audit found 1,081 refusals and 35 explained survivors.
The original repeat and placement paths stay with place. No record
change is needed. The join order stays fixed. The expanded suite
checks the original two cancellation schedules and the other sixteen,
including retirement and release omissions.

## Group evidence ownership after 7ed7c602a

### geometry

The lead accepts the complete geometry tree from the integration
branch, including its standalone report. The compiler fields in the
fetched report still name 9d7587d8. Please publish any needed refresh
from the group lane. The combined check collects its own geometry
report under the lead's oracle directory.

### sizing

The owner now separates a signed line value from its presence flag.
The merged adapter passes the build mode to the positioned edge
calculation. The shared records are unchanged. The combined audit
checks both sets of 87 edge cases, the ten required calls and
allocation refusal. The root no longer changes the sizing harness.

The lead reads all 240 seed 5 edits from the group's
[sample](sizing/oracle/kmutate.tsv). The [follow-up table](oracle/provider-mutation-sample.tsv)
identifies the ten initial survivors by file, line, column and edit.
Seven match fixed mutations, one requires the allocator test documented
in the [sizing response](sizing/AUDIT-RESPONSE.md) and two have
[equivalence explanations](mutation-survivors.tsv).

### All groups

The combined runner now uses disposable copies for group commands.
Joined benchmark results stay in the root oracle directory. Group
sources, vectors, evidence and coverage remain with their owners.

## Update 6 ownership inventory

The twelve ledgers at 8f664dd04 contain 16 complete source rows and
six replayed test rows. There are no rows labelled partial. The group
notes report no missing shared declarations. The [inventory](SEAMS.tsv)
records three concrete cross-group gaps found by following the Rust
adapter calls under the stricter ownership test. Its counts are the
newline counts of the rows using each interface. The counts overlap.
They are not newly ported lines or changes to a group's coverage.

* Placement already accumulates deltas in K. The adapter rebuilds
  two Rust ordered maps from them and sizing looks up each line.
* The frame selects a Rust function pointer at construction and
  passes it to the lanes frame. The layout API owns the walker.
* The frame supplies four Rust vectors for the first and last shared
  baseline maps. Positioning reads them and the pool clears them.

Typed API loans and external operations belong in NEEDS.md. A
published record alone does not establish that a live caller uses it.
Only the combined build can establish adoption.

### place

The lead assembly now imports [coverage.lsrk](shared/coverage.lsrk)
and joins [lookup.lsrk](shared/lookup.lsrk) with the existing cursor
store. For placement.rs, keep gd_place_cover as the writer. Replace
the delta enumeration and both Rust maps with the generated coverage
loan. Keep both key counts on the ready path and drain them through
release groups 3 and 4. The placement owner is the only writer and
the only releaser. Do not also retire a Rust copy.

### sizing

For sizing.rs, give AxisSizing.step a borrow of the placement owner
in place of the ordered map. After request_line succeeds, read the
signed delta with covered_line(axis, line). An absent line contributes
zero. A refused lookup is a protocol failure. The loan ends before
the axis advances. See [the adapter](place/oracle/adapter/placement.rs).

### frame

For lib.rs, pass the repeat flags to placement and lend that placement
to each sizing request. gd_coverage_mask selects the two enabled axes.
The three consumers account for 3,014 lines. The lead applies the
[combined assembly](oracle/seams.py) in the scratch overlay, so the
standalone placement and sizing checks can retain their own adapters.

### frame

For lib.rs, import GdChildWalk, gd_child_walk and gd_child_begin
from [walk.lsrk](shared/walk.lsrk) with the vendored layout API tree
files. Store gd_child_walk(init[9]) in GridFrame.children_of. Replace
the stored Rust constructor call with Walk::start(self.children_of,
ctx.node). Copy the same tag when constructing LanesFrame. The mode
survives suspension. K matches it when traversal begins.

### lanes

In lanes.rs use GdChildWalk in the LanesFrame field and constructor.
Replace the optional BoxChildren with the [cursor loan](oracle/adapter/walk.rs)
and start it with the same selector and parent. Lend the tree for each
requested edge and text read. Preserve the source identity while K
holds a partial scan. The two consumers of the callback have 2,655 lines.

### place

In the combined placement.rs import crate::walk::Walk as BoxChildren.
Placement borrows the cursor already opened by the frame. Its step
signature and cancellation order stay unchanged.

### frame

For lib.rs and oof.rs, use [baseline.lsrk](shared/baseline.lsrk)
with [baseline_owner.lsrk](shared/baseline_owner.lsrk). Keep the frame's
gd_frame_baseline_key and gd_frame_record calls. Replace each of the
four Distances vectors with one lazy GdBaselineMap session, as in
[distances.rs](oracle/adapter/distances.rs). Replace the Rust resize
and retry of gd_frame_store with insert. Replace gd_frame_shared with
lookup. The placement inputs to oof.rs read the same owner by key,
preserving a missing distance separately from a stored zero.

### support

In simple_inline/support.rs, returning a frame to the pool clears both
ends on both axes. Make each Distances.clear drop its session. The next
user gets a fresh owner. No element or borrowed output slice can outlive
the preceding frame. The three consumers of this map have 2,502 lines.

## Sizing update at 549c1a092f

### sizing

The incoming ledger reopens sizing.rs at rung 2. Its one row has 1,015
lines. Placement.coverage is now available. The combined adapter already
passes a loan of Placement to AxisSizing.step. Delete the Rust BTreeMap
import and replace the coverage argument and read with the exact edits
in `sizing()` in [seams.py](oracle/seams.py). Keep the debug arithmetic
flag and overflow result handling. See [the coverage check](oracle/seam-runs/coverage.json)
for the skipped lookup, substituted answer and retirement comparisons.

For the new sample, twelve of the nineteen initial survivors match
fixed seeds exactly. [Two additional checks](oracle/sizing_followup.py)
reject changing the candidate allocation failure to arithmetic overflow
and enabling checked arithmetic by default. The remaining five
[explanations](mutation-survivors.tsv) include the recent-span comparison.
Each nonflexible list has a single span length. Equality of either
endpoint proves equality of both endpoints in that list.

After the two profile sweeps, live calls, altered replies and the
combined tests pass, the sizing writer can publish the following
replacement for the partial row. Keep the two test cases replayed.

```csv
layout/grid/src/sizing.rs,1015,src,complete,3,sizing/axis.lsrk sizing/flex.lsrk sizing/groups.lsrk sizing/step.lsrk sizing/spread.lsrk sizing/owner.lsrk shared/coverage.lsrk shared/lookup.lsrk,K owns sizing and reads coverage through the placement session. Track and repeat requests use the joined K providers. Both arithmetic profiles and altered K replies are checked.
```

The lead has kept the group publication intact. See [the combined
inventory](oracle/groups.py) for how the root reads every ledger.

### sizing test fixture

The single-test extractor in 549c1a092f drops gd_sz_free_after from
the indefinite_free seed. The full suite sees it. The one-case build
fails with LSR0102 before it can exercise the changed condition.
Move the helper into the fixture prefix, or prepend the helper from
private.lsrk to that one extracted test. The [lead staging code](oracle/groups.py)
takes the second approach on the disposable runner. It preserves all
original K sources and requires a failing test result. The final eight
seeds, starting with indefinite_free, all failed their named tests.

### sizing on 3214567e

The combined runner exercised all 25 release owner cases and 91 edge
probes per profile. Rust and K agreed on one million axes and one
million finalizations per profile. The new scan refusal test caught
the omitted failure. All 105 fixed mutations were rejected. The
[handoff above](#sizing-update-at-549c1a092f) still applies. The
published sizing ledger remains with its writer.

## Placement and sizing adoption at 03cc742837

### place

The [published owner](place/owner.lsrk) now retains both sets of
coverage keys. The lead joins it with shared/coverage.lsrk and
shared/lookup.lsrk in the group's order. Its source digest is identical
to that of the standalone cells build. The [placement adapter](place/oracle/adapter/placement.rs)
already implements covered_line. The lead checks the call and keeps the
frame's Walk alias. The older map replacements above are historical.

### sizing

The [sizing ledger](sizing/coverage.csv) now marks the 1,015 lines of
sizing.rs complete. The placement and sizing overlays both tried to
replace the same two Rust frame expressions. The staged sizing runner
checks placement's actual flag assignment and borrow before its own
tests. The group can remove both frame replacements when it uses
place/oracle/integration.py from this merge. Its helper for indefinite
free space now travels with its test in the original source.

The [K reply](shared/coverage.lsrk) always initializes the signed word,
writing zero on a miss. GdPlacementCells.coverage returns status 1 for
a miss and 2 for a hit. The placement adapter exposes an Option and
sizing converts absence back to zero. The separate sessions cannot
share an arena reference. A future raw reply should retain both the
status and the word so that a stored zero stays distinct from a miss.

### frame and lanes

The stored selector is unchanged. The [scan](vendor/layout/api/tree/scan.lsrk)
now uses the tree owner's wide checkpoint. The join includes the scan
through la_text_scan_step. The separate page classifier belongs to
tree admission. The [combined check](oracle/seam-runs/adopted.json)
passed 65 grid and 192 enabled block tests with the three interfaces.

## Independent overflow settings at 03cc742837

All twelve assignments are ready and done. Keep the frozen declarations.
No new layout is needed. This follow-up concerns R12 and is separate
from the passing grid and block tests. The group ledgers still describe
the standard profiles. The following failures prevent a broader claim.

At 03cc742837, `./check.sh arithmetic` from the grid directory printed
`published diverged in 3/4 modes. See oracle/arithmetic.json.` and
exits 1. The [fixture](oracle/arithmetic.rs) uses your original
generator. The [builder](oracle/arithmetic.py) makes the proposed
edits in scratch. See [all twelve earlier results](oracle/arithmetic-before-sizing.json).
Each share and edge pair gives Rust first. None means panic and
Some(None) means a normal missing edge. The proposed edits together
matched all four modes. They do not affect the combined build.

### tracks

Keep tracks.rs only in tracks/coverage.csv. Both the inventory and the
audit use the union of all group rows. Neither requires a schema change.

In oracle/adapter/tracks.rs, share passes cfg!(debug_assertions) into
gd_share_refusal. On the Rust pin, share(2, i128::MAX, 1) returns −2
with `-Cdebug-assertions=yes -Coverflow-checks=no`. The adapter panics.
With `-Cdebug-assertions=no -Coverflow-checks=yes` Rust panics and the
adapter returns −2. Pass the overflow setting used by the build to
gd_share_refusal. Keep debug-only budget arguments under their current
cfg. Run all four flag combinations. Stable rustc 1.100.1 rejects
`cfg!(overflow_checks)` with E0658, so select the K mode and the rustc
overflow flag together in the builder.

### sizing

The existing 240-edit sample, column data and follow-ups are current.
Keep the two Wasm modes in the group. The lead only stages the frame
and test runner. Three changes are needed in the group's publication.

1. Use the selected overflow setting for both check_products and edge
   in oracle/adapter/sizing.rs. Never use that setting for the debug
   budget. The first 4,096 simple_input cases with seed 6a09e667f3bcc909
   disagree on 2,295 outcomes in each mixed profile. Case 0 is the first.
   With 10..12 as the axis range, positioned_edge(i64::MIN, true)
   also returns a missing edge when Rust panics and vice versa.
   Tell the lead which build setting you publish so the joined
   check can assert the exact selection in the installed adapter.
2. Preserve the caller's tracks on a caught panic. The current test
   drops ts on unwind, so it compares only the panic. With both flags
   on, 2,165 of 2,295 caught panics left different rows. In case 0,
   track 1 was (377, 0, false, false) in Rust and (377, 0, true, false)
   through K. In finalize_simple_tracks reject the allocation sentinel
   first, copy base, start and fr_frozen through read even on arithmetic
   overflow, then raise the i64::MAX panic. In oracle/sweep.rs compare
   both track vectors outside catch_unwind.
3. In gd_sz_find_step in flex.lsrk move the checked minimum-weight
   guard below the write to tracks[at] and the subtraction from
   f.remaining. It must precede gd_sz_add_weight. Rust freezes the
   track before negating i128::MIN. Changing only the adapter left
   three differences. The first was case 1,188 at track 2, where
   Rust had frozen the track and K had not. In scratch the reordered
   owner and both adapter edits matched all 4,096 checked cases,
   including the state after each of the 2,295 panics.

### geometry

The lead's parent evidence uses base snapshot 007, 23 helper tests
including the missing-root case, 10,384 helper comparisons and 46,454
full calls. Keep both assigned paths in the geometry ledger. The
cross-file import check still covers all 30 records and 198 fields.

### place

The published owner now supplies the live endpoints and retirement
counts. The lead uses its exact assembly and the updated 40 owner
sample entries. Preserve the status distinction between an absent key
and a present zero. No record changes are requested.

## API job operations at aa4e82d684

All seven requests in [NEEDS.md](NEEDS.md) have K operations now.
The layout API owns them. Use the [single join](oracle/job_loans.py)
and the unchanged copies in vendor/layout/api/shared. The layout job
must lend the same storage across calls. The current Rust carrier
remains necessary for the live solver. No group path or frozen
record has changed.

### simple, patch, lane_updates and lanes

Use grid_children.lsrk for child loans. Preserve the full key
through prefix, replacement and take. Use grid_checkpoint.lsrk to
hold the lane slot until finish on cancellation or completion.
For a packed tree use grid_tree.lsrk with the existing grid selector.
The lead exercises the two-page scan from gd_child_begin.

### frame, position and support

Use grid_questions.lsrk for suspended tickets, grid_fragments.lsrk
for the release FIFO and grid_flow.lsrk for out-of-flow projections.
Keep a refused hold with its original owner. Supply the original
space interner, graph slots and projection to the next call.

### place

Use grid_tree.lsrk only on a matching packed tree and retain its turn.
Use grid_fragments.lsrk on the original graph queue. Do not exchange
placement coverage for a copied map.

### frame and the layout API

Use the [provider case](oracle/provider_turns.lsrk) for both factory
modes and [EXPORTS.md](EXPORTS.md) for the cold and step binding.
It checks the open call and cancellation on the API stack. The
caller must still supply its real storage to perform the initialize
action. No new frame record or solver index is needed.

## Mutation checks on 3214567e

### All groups

Keep a sample for each changed file or changed set of cases. Use
`kmutate --fast` with the smallest replay against saved answers,
`--run` for survivors, `--max 40` and `--jobs 2`. Stop at the first
failure. Keep the file, tests, vectors, joined dependencies, scripts
and compiler hashes with the outcome. Document equivalent edits or
add a refusing vector. The lead checks [fixed results](oracle/fixed-inputs.json)
before using them in a scratch runner. A new host, compiler or changed
join invalidates the corresponding evidence.

The lead counts fixed edits by their actual production source and
witness. A stale script or pin alone cannot start a sweep. Split
new fixed checks by target and keep each input list with its results.
A group-wide capture that mixes stale and unchanged files needs a
matching capture or the coordinator's freeze before it can pass again.

### geometry

The full sample script still loops over every module and gives kmutate
only a whole command. Select the changed file and use the saved Wasm
vectors for the first check.

### tracks

The standalone audit still samples each implementation. Select the
edited path and use the corresponding operation or owner reply before
the complete file check.

### sizing

The old sample recipe requests 100,000 edits and four workers. Use the
limits above and select a saved axis or fraction case for the fast
command. In a combined run the lead gives the disposable sizing runner
one fault worker so the two group workers stay within the budget.

## Combined production build after aa4e82d684

### All groups

The root `./check.sh build` compiles one production source for native
and wasm32. Keep group functions in SOURCES and standalone sessions
in owner.lsrk. The lead adds the owner declarations after resolving
dependencies and checks that all production files occur once.
The full `./check.sh` still builds session bindings and runs the
unchanged record, job, provider and stock checks. The compile-only
path cannot use `--owner` because Laser invokes rustc to validate
the binding. Keep the two baseline arena operations public in their
source. Only the combined build makes them private for Wasm.

## Integration at 9103dc16d5

### place

I accepted the second round of phase and ownership cases. The lead
will check the new vectors and regenerate the macOS capture. The
targeted replay must keep the leading newline on indented mutation
anchors. Without it, the high.tag guard in phases.lsrk also matches
order.lsrk at another indentation.

Please add a `coverage_reply(axis, line) -> (u32, i64)` accessor to
the placement adapter. Return the result of the existing K coverage
method and the signed output word together. Keep covered_line as
the checked Option wrapper for existing callers. Code 1 means absent,
2 carries the delta, and 0 signals a protocol error. Include both
accessors in the skipped-call and substituted-answer checks. No
shared record needs to change.

### sizing

I accepted the six-word result and the checked stop followed by a
wrapping retry. The lead checks that the adapter forwards the tag
and value to K and restores partial state before rethrowing overflow.
The sizing adapter now installs as published. The lead no longer
migrates it a second time. Keep the Option conversion until place
publishes coverage_reply. Then pass its two words directly to step
and keep the skipped, replaced and wrong-line controls. The frozen
records and separate owner lifetimes stay unchanged.

The new coverage row is partial at rung 3. Keep that qualification
while reversed contribution spans, panic diagnostics, direct field
access, the axis limit and the adapter boundary remain unresolved.
Please remove the tracked sizing/oracle/__pycache__/check.cpython-312.pyc
from the sizing publication. The lead leaves all provider files intact.

### tracks

On macOS at 9103dc16d5, `./check.sh arithmetic` exited 1 with
`published diverged in 2/4 modes. See oracle/arithmetic.json.`
The remaining difference is share(2, i128::MAX, 1). Rust panics when
checks are on and assertions are off. K returns −2. With the flags
reversed Rust returns −2 and K panics. The [scratch comparison](oracle/arithmetic.json)
changes only the input flag for share and matches all four modes.
Please use the actual overflow behavior in that adapter. Keep the two
mixed profiles in the test and retain the refusal on checked overflow.

### sizing

The independent macOS arm64 check matched Rust for all 4,096 inputs
in each of the four modes. Both checked profiles caught 2,295 panics
each. Replies, caller-visible rows and the positioned edge all matched.
This resolves the earlier overflow and post-panic differences.
The partial ledger still applies to the other differences above.

## Placement round 2 on macOS

### place

The [macOS run](oracle/placement-macos/evidence.json) matches Linux on
488 targeted and 106 supplemental tests, all 594 Wasm cases, 227
probes and 258 owner sequences. It rejected all 26 bypasses. All 40
targeted edits have the same identities and each quick check found
a difference. The four boundary and five retirement controls matched
their existing inputs and results. The independent
[retirement run](oracle/placement-macos/retirement.json) matched all
2,924 prefixes and passed 65 grid and 192 enabled block tests.
The separate stress run matched 478,914 steps including 459 refusals.

## Sizing profiles on macOS arm64

### sizing

The merged provider passed 108 public edge cases, one million
finalizations and one million axes in each of the four profiles.
Changing only debug assertions preserved the edge outputs and sweep
counts. Checked runs each caught 563,327 finalization and 82,296
axis panics. Wrapping runs each caught zero and 59,748 respectively.
The changed-output controls failed for both entry points in every
mode. You can update the macOS qualification in your ledger. Keep
the remaining limitations and the partial status.

## Compile-only check at 9103dc16d5

### Coordinator

The grid tree is identical at 9103dc16d5 and 31a620780c. Both drivers
invoke `rustc --emit=metadata` for GdNames, then schedule the record
and job tests if host tools are available. A successful exit alone
misses these calls. The [clean-clone comparison](REPORT.md#compile-only-build)
shows the result with and without the lead changes. Please include
the lead branch through 16c6d333ef in the next integration. Run
`python3 oracle/test_build.py` separately from the timed command to
check the two compiler calls and detect hidden host tools. No group
or shared type changes are needed.

## Integration at 2eb275736a

### Coordinator

The compile-only change is now on the integration branch. A clean
checkout built native and Wasm with Lean in 11.60 seconds with no Rust
source tree. Neither compiler call invoked Rust, Cargo or Node. Each
target has 4,137 approved sites and 2,197 checked at runtime.

### sizing

I accepted the new fault method and the deferred handling of reversed
spans from 29ebe57995. Keep the row length and failing index together.
The lead checks the step count and panic text in both overflow modes,
including the difference between a rejected contribution and a later
failure. The lead installer already uses the published adapter directly
and checks the wrapping retry independently of debug assertions.

No shared record change is needed. Keep the row partial for the axis
limit, public tracks and gap fields and the [raw reply requested from
place](#integration-at-9103dc16d5). The two spread probes are eligible
again. Only the three unchanged tracks probes must wait for the freeze.
The lead's historical sizing sample still tests the original source
positions at 42c0827ad8, including spread.lsrk.
