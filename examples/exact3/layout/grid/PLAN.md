# exact-layout-grid handoff

Freeze v1 covers grid at fa6a2bcc. The lead owns the root, shared definitions,
vendor copies, combined evidence and adapter assembly. Each other writer owns
only its group directory, including oracle code, row updates and adapter
fragments. No edits to a sibling or to the Rust pin. Keep the stock Rust tests
intact. Use a private K fixture for an absent producer, document it and exclude
it when linking. Exercise both refusal and successful handoffs.

[GROUPS.tsv](GROUPS.tsv) gives the coordinator the same assignments by
full Rust path. Needs lists production dependencies. The lead's test
also consumes the repeat count from place. Each directory keeps its
own check.sh, oracle, evidence and coverage for the assigned rows.
The lead runs names from the crate root, with place supplying the
repeat-count assertion in repeated_lines.rs. Tracks and sizing delivered
their native adapters. The lead reserved the remaining ten groups and integrated
the subsequent geometry and placement handoffs. All twelve participate in the native grid and block tests.
The published paths and the frozen schema are unchanged. Names uses
the root coverage file. Each other group publishes its own ledger. The
combined check requires the union to cover every source and test once.

Geometry now uses the shared API projections and a 27-operation test
interface. The frame includes its wire module in the scratch overlay.
Each child request loans the current visit prefix for one call. K owns
the order, bounds and refusal. Placement transfers the pending heap,
wide rows, cursor slots and two key lists to the arena at retirement.
An outstanding published item stays with its consumer. The session
cannot retire twice.

### Placement and sizing at 9103dc16d5

The lead installs both adapters unchanged at the coverage handoff.
The placement session owns endpoints. The host currently converts a
coverage reply into an Option and reconstructs its tag for sizing.
Pass the raw pair once place publishes the accessor in the
[lead notes](LEAD-NOTES.md). Only K interprets an absent line.
Sizing writes six result words. It tries checked arithmetic first,
saves the partially updated rows before a panic and retries in
wrapping mode when the host operation wraps. Retain the separate
owner lifetimes and the partial status in the sizing ledger.

## Frozen values and linking

`shared.lsrk` remains frozen at SHA-256
`2418181e227169eeb6c65b91754d896c1c0091a614f39d72a6ab599c8c29a25c`.
The combined check passes all 30 records across files in both directions
and checks all 198 fields on optimized native, sanitized native, Pilot
and Wasm. Additional stable grid types have one defining module each
under [shared](EXPORTS.md). Preserve the layout and name of each.

Compiler 3214567e accepts the same 30 declarations, including nested
values and bool fields. Import each type by name from its defining module.
Direct calls can edit a loan and check a precondition. The baseline tests
import arena operations and the coverage tests import the reply writer.
An owner can import a declaration-only module. On this pin the native
owner builder rejects a module that also defines an executable helper.
Keep the declaration import and join the required function bodies into
the entry file in scratch. The lane's BLOCKERS.md gives the three-file
reproduction and two working variants. Build the production
archive in the following order, stripping imports resolved by the join.

1. `vendor/layout/api/shared.lsrk` unchanged (La types), layout/unit and API
   implementation files needed by the group, each once. This snapshot
   includes vendor/layout/unit/{types,lib,distribution}.lsrk and
   vendor/layout/api/core/{types,ratio,host,budget}.lsrk, followed by
   vendor/layout/api/lengths/{core_power,percentage,calculation,resolve,style_forms}.lsrk
   then vendor/layout/api/views/scroll.lsrk.
   Do not duplicate them in group sources.
2. In the names unit select the UTF-8 prefix of `vendor/base/007/text.lsrk`
   and `base_integer` from `vendor/base/007/number.lsrk`, then grid
   `shared.lsrk`. Keep `fields.lsrk` with the full number module. The
   [snapshot check](oracle/base_snapshot.py) verifies all three files
   before the join. No case table or decimal record enters the names unit.
3. Production groups in table order, then the coverage and lookup
   functions, the vendored tree cursor and text scanner, the selector
   and baseline operations. Add the adapter entry points or tests last.
   List production files in each group’s SOURCES in dependency order.
   Keep standalone owner declarations out of ordinary test joins. Their methods
   should call the same K functions the replay exercises.

For `./check.sh build`, append the seven owner declarations to that
production join, resolving the placement owner's coverage import in
scratch. Check that each production source occurs once. Make
gd_baseline_store and gd_baseline_find private in this join because
Wasm cannot export an arena argument. Both bodies remain in the
module. Keep the original shared files public for imports.

Compile this single source twice with `--lean --release`. The native
archive and wasm32 module must both succeed. The build runs no
tests and requires no Rust toolchain. The ordinary `./check.sh`
also compiles these two targets before the record, job and group
checks. Generate owner bindings for the native overlay separately.
Laser invokes rustc during binding generation.

For separately generated native archives, make each dependency's
functions private in the scratch join. Remove both `@export_abi` and
the `pub` on function declarations. Keep the defining module's public
entries. The overlay checks global K symbols with nm before linking.
The native owner libraries retain independent session interfaces.

The [lead assembly](oracle/seams.py) preserves placement's endpoint
lists until the last sizing loan has ended and the retirement queue
drains them. The frame stores one K selector between traversals. The
tree supplies one edge or text loan per request. A frame owns up to
four independent baseline sessions. Dropping the frame or returning
it to the pool releases their arenas. See [SEAMS.tsv](SEAMS.tsv) for
the consumers and [NEEDS.md](NEEDS.md) for layout API loans.

The full check links the six layout API job modules in a separate
test unit. The [recipe](oracle/job_loans.py) puts unit and core types
first, followed by lists, graph, projection, tree and the six modules.
It shares one copy of the frozen layout declarations. Keep the live
solver's existing typed job calls until the caller can lend that job's
actual tables. No independent job or fragment queue may stand in for
the one that received the request.

Use Gd types, gd_ functions, GD_ constants and test_gd_ tests. Group-private
cursors, storage and constructors stay local. Use Rust declaration order from
zero for sum tags in shared records. Zero is a valid ID. Separate presence
flags are 0 or 1. Ranges are half open, with inline before block and physical
sides TRBL. Units are i32 raw 1/64 px, origins and sums i64, indices u32,
byte totals u64. Margin mask order is inline start/end then block start/end.
Preserve both limbs of wide weights. GdAlignment uses La AlignSelf order.
ContentAlign is Start, End, Center, Between, Around, Evenly, Stretch.
GdLine is Auto 0, Line 1, Span 2 or grid-line error 3. Convert to LaGridLine
only after checking tag and range. Fields naming La values or collections
by ID borrow a slot in the frame's typed tables. A slot is relative to one
owner. Carry the frame generation through suspension and check it on reentry.

## Assignments in dependency order

Paths are relative to layout/grid/src with .rs omitted unless marked tests/.
One writer per row. Standalone differential work can begin in parallel.
The Needs column gives direct integration dependencies in addition to the
layout/api plan. Rust free functions take the gd_ prefix. Methods use
gd_receiver_method in snake case. Keep Rust parameter order, replace a
mutable receiver by edit and pass borrowed vectors by slice or arena.
Use LaRefusal for solver errors. The table names the exchange values.

| Writer | Files | Needs | K interface to other groups |
|---|---|---|---|
| names | named_lines, tests/grid_solver/repeated_lines.rs | place for the test's repeat count | GdNames owns UTF-8 names, occurrences and extracted sizes. gd_valid_name, split, from_areas, merge, resolve calls return GdLine or GdPair. |
| geometry (lead) | style, geometry | API core and lengths | gd_as_self, gd_resolve_alignment and gd_item_alignment return alignment tags or GdAlignment. gd_box_geometry_new and gd_item_geometry_new build GdBoxGeometry and GdItemGeometry. Supply physical/logical conversion, union, edges, ratio, baseline, natural sizing, stretch and keyword helpers. |
| tracks | tracks | API lengths and unit | gd_counting_breadth, gd_unit, gd_share, gd_add_fr_weight, gd_fr_remainder_expand, GdBreadth and GdTrack constructors, GdContribution, intrinsic stage methods, GdPlannedTracks and GdSpread step over track arenas. |
| place (lead) | repeat, placement | geometry, tracks | GD_MAX_GRID_TRACKS=4096. gd_auto_repeat_count, GdRepeatPlan step/count/fit_range/track returning GdTrackIndex. GdPlacement new/step/retire, gd_item_range, positioned_lines. Publish bounds, GdItem order, OOF keys and coverage. |
| sizing | sizing, tests/grid_solver/fractional_tracks.rs | tracks, place, geometry | GdAxisSizing new/step returns GdProgress, contribution_need (None, MinOnly, Full), contribution, area returning GdArea, track_span, positioned_edge, definite-pass checks and gd_finalize_simple_tracks. |
| [position](position/README.md) (lead) | position | geometry | GdPositioned new, needs_intrinsic, shrink, static_entry returning LaOutOfFlow, offset returning LaLayoutPoint. |
| lanes (lead) | lanes, tests/grid_lanes.rs | geometry, tracks, place | GdLanesFrame new/step/can_bookmark. Supply gd_pick_lane returning GdLanePick, tolerance, span, cursor, bitset, extent, geometry, child_solver and definite tracks helpers to lane_updates. Test incremental paths when linked. |
| support (lead) | simple_inline/support, tests/grid_solver/empty_baseline.rs | geometry | GdPrebuilt and GdChildFragments guard operations, GdColPlace parsing, GdPlacedGridItem, edge/min/intrinsic helpers, empty and leaf solve, pool reset on GdFrame. |
| lane_updates (lead) | lanes/incremental | lanes, support | gd_try_answer_cold_grid_lanes returns GdColdResult. Read LaLanesRecord, stage checkpoints, observations and child replacements, publish after a complete append, patch or cold solve. |
| [patch](patch/README.md) (lead) | simple_inline/patch_env, simple_inline/patch, tests/grid_solver/incremental_patch.rs | geometry, tracks, sizing, support | GdCell placement, gd_try_patch_prev_grid returns GdColdResult. Own validation, dense/sparse patch and rollback. |
| [simple](simple/README.md) (lead) | simple_inline | support, sizing, lane_updates, patch | gd_try_answer_cold_grid takes question, context, cold state and edited LaBudget. Return GdColdResult with observation rollback on decline/refusal. |
| [frame](frame/README.md) (lead) | lib, oof, tests/grid_solver.rs | all solver groups | GdFrame, gd_register_grid, gd_register_measured_grid, gd_frame_new, step returning LaStepResult, finished_children, pooling, release and cold hooks. Own OOF queue, position_next, ask_positioned, place_child and publish. |

The repeat count case consumes place but no solver depends on names. The
support writer implements reset against the shared frame slot. Frame exposes
a reset action for its private fields. Avoid linking a second solver to test
a leaf. Supply concrete traces in each directory for combined tests.

## Ownership and failure

* One independent GdNames per axis owns name bytes, unique sorted lines
  and explicit extent. Construct into fresh storage. Release it on refusal,
  clone by value and merge into a fresh draft before replacing the old table.
  Text loans end at return. No solver hold is attached to a resolved edge.
* API owns tree, style and calculation tables, spaces, arena, child lists,
  observed runs, job queue and publication. Grid borrows through a validated
  step context. Frame owns the question, phase and pending discriminant
  (none, contribution, fit inline, layout, positioned intrinsic, positioned
  layout), geometry and all subproblem slots. Only the current step charges
  LaBudget before work. Report remaining credit and progress on normal
  refusal. Discard unpublished work after traps, charge unknown.
* Place owns collection, stable ordering, cursors, sparse occupancy and
  coverage until retirement. Preserve partial first-axis progress if axis
  two fails. Probe and mark have separate 64-cell charges. Transfer retired
  maps to the arena for bounded cleanup. Sizing owns per-axis tracks,
  prefix tables, groups, baseline buckets and flex state. Tracks owns
  spread and planned updates within that axis. Geometry and position retain
  no fragments. Release these drafts with their enclosing frame.
* Frame owns row measurements, untransferred laid-out holds, pending
  children, baselines, scroll and OOF queues. Transfer each child hold once
  into the list or release through the arena. On cancellation retire the
  held suffix, measured IDs and placement maps. GdChildFragments drains
  retained and root holds. Reset all repeat flags before reuse. Lanes
  owns its own child walk, running positions, records and checkpoints.
  Keep completed children only when bookmarking is valid.
* Cold dispatch keeps an observation mark. Support owns prebuilt holds up
  to explicit transfer. Patch and lane_updates stage edits under the API
  transaction. Restore marks and release drafts on decline, cancellation
  or refusal. Only a completed answer transfers one root hold to the job.
  Never replace the previous publication on a failed step. Recheck rollback,
  retry and one-credit schedules with the real arena before integration.

## Frame implementation order

The lead reserved frame in 039a9db75 after checking the coordinator's
tree. The job owns one solver instance. A child question suspends it.
The API keeps the typed tree view, spaces and fragment lists. The frame
keeps only the suspended question, owned handles and numeric progress.

| Rust surface | K operation | Responsibility |
|---|---|---|
| position_next, ask_positioned | gd_frame_next, gd_frame_contain, gd_frame_ask | Choose direct or forwarded entries, establish the containing block, request intrinsic or final child answers. |
| place_child, publish | gd_frame_flow, gd_frame_publish | Choose the shared first or last baseline, compute offsets and the scroll span, transfer the root to the release phase. |
| GridFrame construction and registry | gd_frame_new, gd_register_grid, gd_register_measured_grid | Choose child walk and initialize a fresh phase. |
| advance and step | gd_frame_step | Resume the outstanding operation, charge before work, delegate to the active group and select yield, question, refusal or answer. |
| collect and record_contribution | gd_frame_collect, gd_frame_contribution | Retain measurements and inline revisions until their consumer accepts them. |
| record_layout, place_fragment_with | gd_frame_record, gd_frame_forward | Queue an owned child, project overflow, process forwarded descendants and transfer each hold once. |
| Drop and pool hooks | gd_frame_drop, gd_prepare_grid_frame_for_pool | Retire only untransferred holds. Allow reuse only after the frame is empty. |
