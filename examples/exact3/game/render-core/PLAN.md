# Render core group handoff

Schedule is done. The lead is porting device. Keys and values
have independent writers. Their results landed through the
integration branch. Check the coordinator assignment before
taking a group listed as open. Every group has an implementation
and test harness. Continue from the committed coverage ledger.
The original schema froze in 5e03c9cd.
Assign one writer per group. The lead owns all root files, types.lsrk,
vendor/ and the original schedule oracle. Each new group writes only
inside its own `<group>/` directory. Keep sources and sources.order there,
with a local check.sh, coverage.csv, evidence.json and research.md.
Use `<group>/oracle/` for tests, vectors and adapters. Request changes
under `## For the lead` in `<group>/NOTES.md`. Read LEAD-NOTES.md
at each merge. Each file gets a single coverage claim. The lead keeps schedule
claims in the root coverage.csv. Each other group keeps its own ledger.
The complete 128-path manifest and line counts are in inventory.csv.
The frozen inventory uses BRIEF.md counts and includes the terminal
empty row. Keys and values count physical lines. The combined check
verifies the difference against the reference. See LEAD-NOTES.md
for the aggregate manifest and test staging rules.
The frame writer owns the Rust lib.rs
facade and suite wiring. Cross-module impls belong to the writer of the
Rust file that defines the method. Leave all Rust originals in place.

## Shared values

[types.lsrk](types.lsrk) is frozen at SHA-256
`aa03b4811e6f1109d80c5d7819b3ab17f24d35cdf233d6c7fa98db75ad318de8`.
Keep all original declarations there. New shared records and their
operations live in shared/ under the lead. See [exports](EXPORTS.md).
Use Rc names for records, RC_ for constants and rc_ for functions. Qualify
private functions by group and test entries with test_rc_. Keep all
private owner state and invariant-bearing constructors in their own module.
The public records are untrusted values. A session or row number alone
never grants authority. Revalidate tag, lifetime, producer, range and
generation before indexing the owner's live storage. Fault injection is
development-only. The typed refusal code is the decimal part of Edddd,
with a span of arguments in wire order.

At compiler 3214567e, stage types.lsrk unchanged beside native consumers
and use e.g. `from "types.lsrk" import RcExtent, RcTile`. The lead exercised
all 98 names and 484 fields from the unchanged file using a native Lean
library build and three-arm tests. Use imports for native work, including
record-only test dependencies. No selective schema generation is needed. Public numeric, boolean and nested record fields can cross modules.
Import every named record directly from its defining file. Use u32 raw binary32 payloads,
u8 flags 0 or 1 and explicit tag plus payload for shared alternatives.
Reject unknown tags. Use direct f32 arithmetic inside a function, with
gradual underflow and contraction disabled. Do not send NaNs through
floating conversions when copying bytes. Slots, lengths and offsets
are u32, accumulated work, ticks and byte totals u64. Text is validated
UTF-8. String ids are interned by bytes in the renderer, with 0 absent,
1 color and 2 depth. Array indices are zero based and use separate
presence fields where optional. A matrix spans 16 words in column order.
An owner id indexes the full canonical game owner, including instance key
bytes. Retain no borrowed slice, pointer, or host type id.

For K siblings, use Slice[RcOrderEntry] to read numeric rows and
edit Slice[RcOrderEntry] to write them. Import the functions from the
provider and the types from types.lsrk. The normal check imports all
98 copy functions in a third module and replays every field on native
and Wasm. The direct SlabView ABI variant also runs. Record arguments,
return values, edits and borrowed arenas work across these edges.
Local fixed arrays of imported numeric records fit up to 4,096 bytes
in the function. A boolean record can travel as a value. Use numeric
flags in a shared row array. Keep payload sums and private helpers
in their defining module. Keep arena borrowers internal to the graph.

Use ./check.sh build for the production native library and wasm32 module.
The production graph still includes private helper calls across files
without public imports. For example, keys/prepared.lsrk needs rc_key_offset
from keys/keys.lsrk and gd_copy from the data provider. Join those closures
in scratch. Stage types.lsrk once, then shared/sources.order, then
the groups below in order. Resolve imports against the resulting symbol
table and strip them only in scratch. Keep the comparison programs and
test suffixes for ./check.sh. Vendor game/core, game/data, game/math,
gpu/device and gpu/manifest unchanged. Include only used units.
The storage join already includes the game-data tree through gd_op
and the math closure for gm_admitted and gm_pose_lerp. Use their
existing names. Keep unrelated namespaces separate. Keep private provider records in their provider module. Document any
temporary local dependency in research.md. See [LLP 0040.001.000](../../../../llp/0040.001.000-native-record-imports.rfc.md#what-can-cross-a-file-boundary).

## Ownership and commit points

* One RcRenderer session owns the producer slots, registrations, world
  cursor, pose set, subscriptions, seats, epochs, counters and GPU root.
  It borrows Sim and each View for a call. Read all changed world rows
  before the overlays. Preserve the old seat and known keys on refused
  reads. Record the new serial only at commit. A restart invalidates
  lifetime-relative caches. Forget removes only that view's subscriptions,
  waiting rows, records, pose uses, schedule and device references.
* Each registered producer owns its state and a store. Registrar is an
  exclusive construction loan. Publish a slot only after look uniqueness,
  geometry, bindings, key agreement and pipeline validation. Changes lends
  immutable rows, Records grants the matching store edit access. Implement
  generic looks and producer variants by static specialization. A producer
  gets no world or device access. Callback cycles become ordered requests
  and explicit typed results collected by the calling owner.
* Store owns the record free list, indices by scope and owner, order
  chunks, counted membership, spatial state, payload and clip tables.
  Retain new references before retiring old ones. Release backing runs
  once, after the last referencing scope drops. The pose allocator owns
  sparse and dense slots, free runs and both generation mirrors. Turn on
  tick change only, settle breaks in both endpoints. The geometry owner
  tracks users by scope and arrival ranges. Dirty runs belong to each
  mirror until a successful upload. Device rebuild replays arrived bytes.
* The frame owner borrows the seat and immutable schedule, owns fit
  cameras, up to 64 tiles, pass batches, ordering scratch, report rows,
  commands and bytes. Resolve and validate all passes and batches before
  preparing uploads. Publish only a complete frame or report. GPU owns
  resource generations, lazy pipeline tables and attachment references.
  Release named and shared targets at final retirement. On device loss
  rebuild from retained CPU mirrors. The host executes published commands
  and transports opaque producer inputs and results.
* K owners allocate arenas or pools, account for each attempted operation
  and reserve release work before unlinking. Return RcProgress on a
  resumable operation, with status 0 done, 1 refused, 2 full, 3 cancelled,
  4 poisoned, detail indexing RcRefusal. On ordinary refusal retain the
  committed prefix and report completed and remaining work. Cancel drops
  unpublished allocations in reverse order. Discard a trapped candidate
  with unknown charge. Never resume from edited scratch after a trap.
  On close the session releases seats, GPU references, stores, pose and
  registration tables and finally the intern pool.

## Group interfaces and integration order

The operations below omit exclusive owner and scratch parameters. The
README indexes public spellings. Produce deterministic replay fixtures
for an unavailable provider and replace them at integration. A fixture
earns no provider coverage. Split cyclic calls at the stated data boundary.

| Wave / writer | Needs | K boundary and publication |
|---|---|---|
| 0 schedule | schema | rc_scheduled_pass_color and depth_only construct RcScheduledPass. rc_validate_tile_rect checks extent. rc_screen_matrix writes 16 words. rc_depth_targets_new, rc_fitted_camera and rc_fitted_push_tile validate then install into the frame's fit storage. |
| 0 values | core, math | rc_view_math_of, project and project_2d_pair borrow camera and pose words, publish RcViewMath and optional projections. rc_list declares RcPlace. rc_refusal encodes ordered argument spans. Own the RenderFault tag map. |
| 0 keys | manifest, core data | rc_shader_assemble and rc_shader_snippet_pack own text and field layout. rc_shader_keys_decode returns sorted rows and tail offset. rc_table_builder_insert records provenance. Prepare keys against an immutable slot list before install. |
| 0 storage | core data, math | rc_mirror_set and drain publish dirty byte spans. rc_list_insert/remove publish moved RcOrderEntry rows. rc_poses_turn and set update endpoint mirrors and issue pose loans. Return change spans to observers. |
| 1 spatial | values, storage | rc_spatial_sync takes changed bound and pose ids. rc_spatial_plan returns ordered visible spans for a matrix. Apply edits via observer rows without direct store callbacks. |
| 1 assets | storage, device schema | rc_geometry_write checks ranges and publishes reaches. rc_layers_write owns mip queues. rc_registrar_sampler_address publishes checked descriptors to registration. |
| 2 records | storage, spatial, assets | rc_store_set/remove consume scope, owner, part and RcDraw, emit RcRecord edits and wake spans. rc_records_alloc_clip and counted membership own checks before publication. |
| 3 producer | schedule, values, keys, records | rc_producer_register, sync, fit, frame, draw and report dispatch typed loans. rc_rows_push builds ordered changes. rc_registrar_displayed_tick installs the time writer. Return declarations, edits and requests to the session. |
| 4 device | assets, keys, producer | rc_gpu_prepare, emit, rebuild and retire consume checked batches, writer and attachment descriptors. rc_frame_data_write fills view-local bytes. Return command spans and retired handles. |
| 4 arrival | producer, records | rc_records_wait_for_ready and cancel_wait own the shelf queues. rc_renderer_pending_scopes reports waits. Return invalidation rows to sync and never publish before a scope is ready. |
| 5 sync | producer, storage, records, arrival | rc_renderer_new, add, advance, sync and forget own the session and seat transaction. Emit invalidations and retire requests to device. |
| 5 passes | device, schedule, values, records | rc_pass_draw queues checked batches. rc_phases_plan orders them. rc_pixel_prepare and rc_post_schedule return viewport and merged schedules. Lit owns view lighting admission. |
| 6 frame | all above | rc_renderer_frame, frame_scheduled and report own preparation, publication and report totals. Join Rust facade, real provider requests and dependent integration with lead. |

## Evidence

Use [PORTING](../../PORTING.md) and keep mutation sources and raw matched
samples. Compare stock and equivalent optimized Rust with K. Rebuild
the crate and exact-game-2d from a scratch adapter overlay before claiming
rung 3. Compare the whole integrated path again in a separate optimization
pass. Shipping Rust stays until each workload clears parity with uncertainty,
memory, failure and ownership evidence.

## File assignments

[GROUPS.tsv](GROUPS.tsv) gives the same partition with full paths for
dispatch. The needs column names in-crate integration dependencies.
A ready group can start on the schema and its own oracle immediately.
The 850-line schedule slice is complete and stays together. The coordinator assigns open
groups. A missing dependency can use a local stand-in while the
provider is being written. Record it and adopt the provider on merge.
External providers appear in the wave table above.

Paths below are relative to the indicated directory and omit the .rs
suffix. Counts include the terminal empty line as in the brief.

| Writer | src/ | tests/ | Files | Lines |
|---|---|---|---:|---:|
| schedule | schedule, depth_fit | lit_scheduled, post_baseline | 4 | 850 |
| values | view, looks, faults, refusal | rig, rig_fixes, refusal_wire, fallback_contract | 8 | 2082 |
| keys | keys, keyed, baked, shader, snippet | key_refusals, keys, support/selections, baked_warnings, track_text | 10 | 2413 |
| storage | mirror, order, poses | consumer_laws, pose_ends, pose_runs, pose_partial, unit/span_bounds, unit/payload_runs | 9 | 3305 |
| spatial | spatial, spatial/cell, spatial/geometry, spatial/store | spatial_bound, spatial_transition, unit/cull_edits, unit/cull_frame, unit/cull_geometry, unit/cull_work | 10 | 2097 |
| assets | records/geometry, layers, registrar_samplers | asset_geometry, mips, mesh_transfers | 6 | 1939 |
| records | records, records/seams, clip, counted | lifetimes, counted, unit/counted_membership, unit/reaches, order_pose, scopes3 | 10 | 3537 |
| producer | adding, producer, producer/registrar, producer/sync, rows, time | changed_looks, producer_time, displayed_tick, pose_reads, refusals, model_limit | 12 | 3010 |
| device | gpu, gpu/emit, gpu/named, gpu/pipelines, gpu/msaa, zero_base, buffers | common/device, frame_buffers, gpu, lazy_pipelines, schedule2, zero_base | 13 | 5399 |
| arrival | arrival | shelf_model/constructors, shelf_model/mod, shelf_model/pictures, shelf_model/reference, shelf_ready, shelf_waits | 7 | 2509 |
| sync | renderer, renderer/pose_map, renderer/sync, renderer/world | marked2, pose_filter, pose_remove_order, notification_cost, restarts, lifetime_and_unwind, render_lens, told_pose | 12 | 3877 |
| passes | batch, phases, pixel, post, lit | passes, passes/attachments, round3, unit/blended_depth | 9 | 4728 |
| frame | lib, frame, frame/plan, frame/report, report | common/mod, common/motion, common/yard, suite, suite/registered, arena, defects, hostless, mesh, round2_mesh, measure, steady_alloc, steady_alloc_all | 18 | 5670 |
| Total | 53 sources | 75 tests and fixtures | 128 | 41416 |
