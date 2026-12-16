# exact-game-core parallel port

Use the Exact3 reference in [PORTING](../../PORTING.md) and the current
compiler pin in the coordinator environment. This is an
experimental design. The file map at the end covers 166 files and 55,081
lines using the brief's counts (including the terminal empty line).
[GROUPS.tsv](GROUPS.tsv) assigns each Rust file once, in build order.
The lead maintains the frozen declarations, aggregate files, finished
base implementation and the world group. Each other writer changes only
`<group>/`, including its own check.sh, coverage.csv, oracle and NOTES.md.
Send shared type requests under `## For the lead` in that file and read
[LEAD-NOTES.md](LEAD-NOTES.md) after each merge.

The two smaller assignments now form **delivery** (1,080 lines). Its
chance, compact section and Garden files already passed rung 3 in the
lead's base join. Reuse those three rows and their implementation in place.
The remaining work is outbox, cues and hash. **Pose** owns affine math
and root fallback, separate from the intrusive lists and traversal in
**tree**. World has six direct consumers including integration. Every
group can begin with the frozen values, the files below and test-only
provider fixtures. Ready means the first slice can start. The needs
column lists in-crate dependencies for full integration. Schema and
saves already have the base part they need from delivery.

## Frozen interface for the first parallel join

Only the lead writes [types.lsrk](types.lsrk). Its frozen SHA-256 is
`749d98737019b5cf8abe3594bc7f9a91b5434ad51f88e913b339f4ec2a8b942f`. The table
below and this file establish the first join. Use the actual field spellings
in the file. A payload-bearing sum has a tag and an accompanying row.
GcDraw carries both key words, the draw and admission status. The only
group-specific types outside this file are private to one writer, e.g.
the Garden fixture row. Share no new record by defining it twice.

Each group supplies deterministic Rust vector harvesting and a K replay
entry for the crate's check.sh. Retain the original tests in Rust. Mark
a test file replayed only after covering every case. The two Garden tests
already restated remain complete. Each writer records its assigned rows in
its own ledger. World lists the four chance projections in world.rs
with their base receipt. The root coverage.csv holds only untouched
assignments awaiting a group ledger. Generate the 166 rows with
`python3 oracle/ledger.py --groups`. The combined check writes that
report in scratch and validates the receipts again without --groups. Check the original
tests and a real dependent against a forwarding adapter before assigning
rung 3. Only the coordinator sets rung 4. All other evidence and host
boundaries follow [PORTING](../../PORTING.md).

## Link and ownership contract

The root check starts with [base/join](base/join) including types.lsrk
and the vendored data files once. Append [base/data.join](base/data.join)
for the shared reader, codec and shape operations used by Delivery,
Schema, Events and Tree. This includes the caller-stack version
of gd_traverse needed by Game Data's wire fixture. Its sibling
gd_skip still uses Delivery's bounded stack. Both manifests use
paths relative to core.
Then read [shared/join](shared/join) in order, including the Game
Derive modules after their Game Data dependencies. See the
[provider index](PROVIDERS.md) for the corresponding operations.
The combined projection gives private Data and Derive helpers
module-specific names. Use oracle/shared.py for a group build
that consumes the same modules.
Skip those exact prelude paths when reading Delivery's standalone manifest.
All other duplicates are errors. Append group libraries in GROUPS.tsv
order, then test functions only in their own test builds. List production
K source paths in `<group>/join`, one per line relative to the group.
Exclude the shared prelude, tests, oracle files and fixture replacements.
Each writer documents the local order and runs its own check.sh from
its directory. Prefix types with `Gc`, constants with `GC_`, operations with
`gc_` and test entries with `test_gc_`. Qualify internal helpers with
their group too. Keep owner-private records private. Use named arguments,
`edit` for one exclusive loan, and scalar/slice entry points for separate
modules. Keep sum-dependent calls inside the join
([LLP 0040.001](../../../../llp/0040.001-game-workspace.research.md#canonical-data-and-chance)).
Use the source file to resolve extensions, e.g. history writes Sim.advance_views,
views writes Sim.present, frames writes the underlying frame transaction.
The [interface index](README.md) fixes the corresponding K names.

* **Storage.** A session of the simulation owns its world, input queues,
  trace, outbox, presentation and fork credit. Give each subsystem K arenas
  or pools with an explicit root. Pass loans of these stores to operations.
  Never retain a slice across calls. A range is relative to the owning
  table. Check bounds before slicing, generation before reuse and reference
  capacity before retaining. Reserve release work before unlinking the last
  reference. Drop unpublished allocations in reverse acquisition order.
  Shared rows survive until the final root releases them. No global mutable
  registry, callbacks into Rust or saved addresses.
* **Data.** The lead defines the portable exchange types below. A group
  defines its own concrete owner, private row layout, diagnostics and
  specialized game data. Generate or hand-specialize K dispatch per list,
  game and shape. A schema id selects a checked operation, never an address.
  Preserve tag order and canonical signed zero and NaN rules. Validate UTF-8
  when accepting bytes. Slices and indices have u32 lengths, byte totals,
  ticks, digests and work charges are u64. Use explicit wrapping only where
  the algorithm does. The host can transport bytes, clock calls, persist
  files and schedule work. K decides sizes, admission, order and publication.
* **Failure.** Ordinary rejection returns its typed reason, position and
  exact progress/remaining budget. Finish validation and reservations before
  changing visible roots. Charge attempted work once. On cancellation drop
  the candidate and keep committed results. An unexpected trap discards the
  unpublished job with unknown charge. Quarantine a poisoned store without
  running destructors again. Refuse all calls on a poisoned simulation and
  recover via checkpoint open. Present/view aborts preserve committed
  results and force a retry. See [LLP 0041](../../../../llp/0041-before-parallel-ports.research.md#parallel-handoff).
* **Cycle cuts.** Build against records first. Tick and view callbacks are
  statically selected K functions. Pass immutable frame inputs and return
  their effects to the calling owner. A group can test with deterministic
  fixture rows in its own test join while a provider is pending. Integration
  replaces those fixtures with actual owners before claiming covered calls.
  A K dependency still pending gets a local port in the consumer's group,
  identified in research.md for consolidation.

## Native imports and portable builds

The Update 7 import and field probe on 3214567e accepted the same
37 of 49 shared record layouts as 335a4d45. The eligible names are GcTick, GcPlayer,
GcEntity, GcIdentity, GcClock, GcRollKey, GcDraw, GcSpan, GcHandle,
GcBlockResult, GcLifetime, GcForkBudget, GcForkRefused, GcCapture,
GcRay, GcInbound, GcAxis, GcContentEdit, GcCueKind, GcCueKey,
GcMessage, GcCue, GcVec3, GcQuat, GcPose, GcTransform, GcWorldPose,
GcSettings, GcPhase, GcPresentReport, GcSize, GcRect, GcInsets,
GcViewId, GcViewReport, GcDescription and GcSaveHeader.
Keep GcPhase private because its valid range is narrower than its field.

For consumers of these public layouts, generate one provider with
`python3 "$core/oracle/imports.py" "$work" GcCue` or name all
the records the graph needs together. The script emits fields.lsrk
and includes all necessary declarations in definition order. Each
sibling imports the types directly from that file, nested ones
included. For the cue example both modules start with the following.

```text
from "fields.lsrk" import GcCue, GcCueKey, GcTick, GcEntity, GcSpan
```

See [the three-module test](oracle/record_graph/app.lsrk) and its
[editing function](oracle/record_graph/keys.lsrk). A record with a
boolean field travels one at a time. Slice rows must contain only
numeric fields, including those inside other records. Give each
public record one definition. Use the same explicit targets as the
joined build, native64 and wasm32.

The chance replay imports five records. Its address tests call
gc_draw across files and receive GcDraw. The compact replay imports
GcBlockResult and projects the four status constants from types.lsrk.
List plain implementation bodies without generated imports in the
group join manifest. Keep GcProgress, GcRefusal, GcPointer,
GcContact, GcInputEvent, GcEmission, GcOwner, GcLens, GcCamera,
GcShot, GcLoadFailure and GcDifference in the ordered join. Each
depends on a sum. The combined library uses that join for the
complete graph and its private helpers. The root
`./check.sh build` builds the combined production library on both targets
without the Rust tree. The full check also runs every landed group check,
the lead's differential replay and adapter. Each test entry must be
complete in the version 2 report with a successful process exit and
a true ok field. Imported tests run when their own file is named.
An invalidated native run needs a rerun with a longer timeout. The root evidence distinguishes
group check exits from coverage claims in individual ledgers.

## Persistent native owners

[oracle/build.sh](oracle/build.sh) also runs the
[owner build](oracle/adapter/owner.py). Each native owner has one
entry file, one generated Rust binding and one static archive. Keep
the executable methods and private helpers together in that entry.
Share imported public records through fields.lsrk. The break page
imports GcEntity there. When a helper also has a public joined ABI,
the private entry drops the export annotation to avoid a second
definition at link time. Keep these owner files out of the flat join.

For Wasm, create the owner inside the replay, pass loans for inputs
and results and compare the same sequence of calls in one invocation.
The World receipt checks that each driver starts with its native
source. The [runtime audit](oracle/adapter/bypass.py) instruments
each method and both construction calls. Keep the packed controls
in a separate executable so their omissions remain testable too.

## Exchange vocabulary

Names below omit the `Gc` prefix. These are value contracts. Only the owner
can translate an index into a live loan or publish an updated root.

| Values and sums | Interpretation and publisher |
|---|---|
| Tick, Player, Entity, Identity, Clock, RollKey | Tick u64, player u8, store index and generation u32, logic and content u64, seed and tick u64. World lends Clock. Chance constructs two-word addresses including custom keys. |
| Span, Handle, Progress, BlockResult | Owner-local first/count, slot/generation, status with completed and remaining work, compact block status with position and length. A rejected block publishes no bytes. |
| Lifetime, ForkBudget, ForkRefused, Refused, Capture | History issues identities and captures. Retain the schema and every store, resource, input, trace, argument, outbox and capability root as one snapshot. Restore keeps lifetime, open/fork/load allocate fresh ones. |
| PointerPhase, ContactSlot, Ray, Pointer, Inbound, InputKind, InputEvent | Events owns quantized samples and payload storage. Preserve tags 0 through 6 and opt-in contact 7. Queue owns admission order and target tick. |
| CueKind, CueKey, Message, Cue, Policy, Outbound | Delivery owns bytes, per-source sequence and emitted digest. Confirmed history controls removal. |
| Pose, Transform, WorldPose, Size, Rect, Insets, Lens, Camera, Shot, ViewId | Tree publishes derived poses. View owns its rig, camera, cut and overlay. Only Transform is saved among these values. |
| Settings, Owner, Change, Curve, Phase, PresentReport, ViewReport | Scope owns dependency edges. Looks owns canonical instance keys, rows and birth serials. Frames commits the whole result. Phase is a checked 16-bit fraction held in u32. |
| Description, SaveHeader, LoadError, Section, Difference | Schema publishes ordered declarations. Saves owns parsed spans. Tools retains bounded text and the ordered field path. Diagnostics refer to their owner's checked detail table. |

## Dependency and publication order

Read top to bottom within a wave. An entry names its direct prerequisites
for a production join. Group-level signatures here omit loans of the
owner's private tables. Test fixtures can arrive earlier than their consumer.

| Wave / writer | Needs | K interface, state and release |
|---|---|---|
| 0 delivery | data | Use the finished base join for addressed chance, four World rolls and compact sections. Append Message/Cue and drain through a tick by Policy. Retain pending bytes and digest separately. Release drained payloads after transfer. |
| 1 schema | delivery (base), data, derive, store | Registration to immutable schema or SimError. Validate ids, writers, costs, engine keys, hooks and page policy before sealing. Histories and checkpoints retain the schema. |
| 1 pages | data, store | PagedMap and EntityMap insert, remove, range, changes and canonical stream. Own paths, retained roots and page pool. Copy on first write and poison on unwinding comparison. |
| 1 events | data | Input apply, fold, consume and ordered messages by Player. Own held states, press limits and anchors. Separate development reservation from delivery builds. |
| 1 motion | math | Sampling word functions, Track fraction and Keep deadline entries. Own the wake index, replace or unlink on change. Looks supplies changed rows. |
| 2 world | schema, pages, delivery, store | World spawn/get/query, resource and scratch loans, stage then commit. Own allocator, columns, capabilities, breaks and scratch epochs. Return loans on ordinary failure. Clear scratch on first use, exclude it from capture. Pass entity edits to tree. |
| 2 pose | world, math | Pose admission and fallback, finite checks, affine composition and polar decomposition. Borrow transforms and parent values. Return derived pose and matrix data to tree. |
| 2 tree | world, pose, math | Parent operations, children, subtrees, validate, propagate. Own links, marks, epochs, dirty roots and fallback admission. Publish derived pose/matrix changes and breaks in order. |
| 2 content | schema, world | Describe/export and resolve checked content, LookRows and bake declarations. Retain sealed roots by digest, release staged edits on refusal. Supply initial and replacement values to queue. |
| 2 reads | world, tree | Read loans, before thresholds, row, page, resource and query observations. Recorder owns dependency deltas pending frame commit. Exclude capability access. |
| 2 looks | motion, content | Looks, publications and restart log. Stage rows and name-index changes by owner. Resolve birth, deduplicate, commit then retire replaced storage with retry cursors. |
| 2 queue | events, content | Sim.input, set_args, send and recording. Validate time, topics, presses, arguments and content before inserting into pending rows and log. Check recording generation on restore, release consumed prefix. |
| 3 frames | reads, looks | Present closures, scope table, prepare and publish. Own scope membership, reverse dependencies, pending breaks and frame scratch. Swap rows, edges and deadlines together. Discard failed staging and retry whole. |
| 3 history | world, tree, queue, delivery, frames | Game dispatch, Sim.new, edit, step, advance, confirm, deliver, Checkpoint.open, restore and fork. Own poison, lifetime, edit serial, credit and snapshot pins. Install complete capture before releasing previous roots. Advance calls the selected view hooks. |
| 3 views | history, frames | Sim.present, view, advance_around and audit. Validate lenses, stage by ViewId, commit camera and overlay together. Host owns view lifetime. Pass read-only results to renderer. |
| 4 saves | history, delivery (base) | Save/hash, inspect, compact, migrate and adopt. Validate header and sections into detached capture. Restore atomically, drop scratch on rejection. |
| 4 archives | saves, durable | FrozenSnapshot, BackgroundSaver and autosave delta, assemble and compact. Own frozen pins and queue, release on cancel/finish. Advance durable roots only after successful publication. |
| 4 tools | saves, pages, frames | First difference, permuted script, warnings, watches and wake explanations. Own temporary twin histories, retained observations and paths. Keep development state out of delivery. |
| 5 integration | all | Root re-exports, Tick and Player data contracts using shared definitions, trait refusal twins, suite discovery, games, list measurements and acceptance. Join selected functions, run full fixtures and verify release omissions. |

## File assignments

All paths are relative to `game/core/`. Inline tests and cfg arms stay with their source.

| Writer | File | Kind | Lines |
|---|---|---|---:|
| delivery | `src/chance.rs` | src | 52 |
| delivery | `src/save/lz.rs` | src | 217 |
| delivery | `tests/roll_at.rs` | test | 72 |
| delivery | `src/outbox.rs` | src | 289 |
| delivery | `tests/cues.rs` | test | 239 |
| delivery | `tests/hash.rs` | test | 211 |
| schema | `src/registry.rs` | src | 1048 |
| schema | `src/engine.rs` | src | 381 |
| schema | `tests/declarations.rs` | test | 352 |
| schema | `tests/derive_names.rs` | test | 41 |
| schema | `tests/description.rs` | test | 26 |
| schema | `tests/data.rs` | test | 327 |
| pages | `src/paged.rs` | src | 555 |
| pages | `src/paged_index.rs` | src | 478 |
| pages | `src/paged/stream.rs` | src | 59 |
| pages | `tests/paged.rs` | test | 409 |
| pages | `tests/paged/registration.rs` | test | 54 |
| pages | `tests/paged_bulk.rs` | test | 102 |
| pages | `tests/paged_comparison.rs` | test | 283 |
| pages | `tests/paged_difference.rs` | test | 120 |
| pages | `tests/paged_edit_work.rs` | test | 145 |
| pages | `tests/paged_identity.rs` | test | 249 |
| pages | `tests/paged_range.rs` | test | 116 |
| pages | `tests/paged_set.rs` | test | 314 |
| pages | `tests/paged_unwind.rs` | test | 217 |
| events | `src/input.rs` | src | 1213 |
| events | `src/input/contacts.rs` | src | 148 |
| events | `src/development.rs` | src | 85 |
| events | `tests/input.rs` | test | 526 |
| events | `tests/input_tags.rs` | test | 23 |
| events | `tests/input_fixes.rs` | test | 746 |
| events | `tests/development_delivery.rs` | test | 95 |
| motion | `src/sampling.rs` | src | 130 |
| motion | `src/deadlines.rs` | src | 368 |
| motion | `tests/sampling.rs` | test | 701 |
| motion | `tests/track_deadline.rs` | test | 73 |
| motion | `tests/track_phase.rs` | test | 635 |
| motion | `tests/deadlines.rs` | test | 157 |
| world | `src/world.rs` | src | 388 |
| world | `src/resources.rs` | src | 433 |
| world | `src/scratch.rs` | src | 173 |
| world | `src/staged.rs` | src | 109 |
| world | `tests/boundary.rs` | test | 173 |
| world | `tests/lending.rs` | test | 86 |
| world | `tests/miri.rs` | test | 234 |
| world | `tests/scratch.rs` | test | 177 |
| world | `tests/scratch_boundaries.rs` | test | 126 |
| world | `tests/staged.rs` | test | 127 |
| world | `tests/dense.rs` | test | 530 |
| world | `tests/dense/twins.rs` | test | 173 |
| world | `tests/cow_paging_020.rs` | test | 303 |
| world | `examples/dense_digest.rs` | example | 12 |
| pose | `src/pose.rs` | src | 81 |
| pose | `src/hier/affine.rs` | src | 279 |
| pose | `src/tests/old_step.rs` | test | 355 |
| pose | `tests/fallback_contract.rs` | test | 1166 |
| pose | `tests/hier/compose.rs` | test | 466 |
| tree | `src/hier.rs` | src | 820 |
| tree | `src/hier/api.rs` | src | 241 |
| tree | `src/hier/copy.rs` | src | 146 |
| tree | `src/hier/validate.rs` | src | 187 |
| tree | `src/tests/hier.rs` | test | 109 |
| tree | `tests/hier/breaks.rs` | test | 302 |
| tree | `tests/hier/copy.rs` | test | 179 |
| tree | `tests/hier/follow.rs` | test | 312 |
| tree | `tests/hier/history.rs` | test | 328 |
| tree | `tests/hier/lists.rs` | test | 385 |
| tree | `tests/hier/main.rs` | test | 432 |
| tree | `tests/hier/reads.rs` | test | 561 |
| tree | `tests/hier/refusals.rs` | test | 362 |
| tree | `tests/hier/subtrees.rs` | test | 213 |
| tree | `tests/hier/work.rs` | test | 308 |
| content | `src/content.rs` | src | 671 |
| content | `src/authoring.rs` | src | 660 |
| content | `src/authoring/command_value.rs` | src | 149 |
| content | `src/look_read.rs` | src | 113 |
| content | `src/look_rows.rs` | src | 313 |
| content | `tests/content.rs` | test | 530 |
| content | `tests/content_initialisers.rs` | test | 859 |
| content | `tests/look_bake.rs` | test | 230 |
| content | `tests/look_rows.rs` | test | 195 |
| reads | `src/read.rs` | src | 426 |
| reads | `src/tests/read_routes.rs` | test | 316 |
| reads | `src/tests/read_lifecycle.rs` | test | 105 |
| reads | `tests/before.rs` | test | 141 |
| reads | `tests/marks.rs` | test | 130 |
| reads | `tests/present_reads.rs` | test | 451 |
| looks | `src/looks.rs` | src | 1222 |
| looks | `src/publish.rs` | src | 509 |
| looks | `src/publish/name_work.rs` | src | 123 |
| looks | `src/restarts.rs` | src | 218 |
| looks | `src/tests/look_proof.rs` | test | 189 |
| looks | `src/tests/present_values.rs` | test | 71 |
| looks | `src/tests/present_publication.rs` | test | 245 |
| looks | `src/tests/present_retirement.rs` | test | 160 |
| looks | `tests/publications.rs` | test | 102 |
| looks | `tests/hints.rs` | test | 124 |
| looks | `tests/spare.rs` | test | 191 |
| queue | `src/sim/inputs.rs` | src | 197 |
| queue | `src/input_recording.rs` | src | 138 |
| queue | `src/queued_tests.rs` | test | 96 |
| queue | `tests/held.rs` | test | 216 |
| queue | `tests/queued.rs` | test | 96 |
| queue | `tests/input_current.rs` | test | 278 |
| queue | `tests/development.rs` | test | 193 |
| frames | `src/present.rs` | src | 785 |
| frames | `src/present/driver.rs` | src | 235 |
| frames | `src/present/publish.rs` | src | 401 |
| frames | `src/present/scopes.rs` | src | 484 |
| frames | `src/present/shared.rs` | src | 108 |
| frames | `src/present/targets.rs` | src | 219 |
| frames | `src/tests/present_machine.rs` | test | 389 |
| frames | `src/tests/present_prepare.rs` | test | 907 |
| frames | `src/tests/present_reads.rs` | test | 139 |
| frames | `src/tests/present_table.rs` | test | 133 |
| frames | `src/tests/instance_edits.rs` | test | 191 |
| frames | `src/tests/scope_turns.rs` | test | 398 |
| frames | `tests/gather.rs` | test | 594 |
| frames | `tests/scopes_at_one_place.rs` | test | 68 |
| frames | `tests/present_cost.rs` | test | 128 |
| frames | `tests/present_fixes.rs` | test | 498 |
| history | `src/checkpoints.rs` | src | 293 |
| history | `src/sim/types.rs` | src | 182 |
| history | `src/sim.rs` | src | 869 |
| history | `tests/poison.rs` | test | 629 |
| history | `tests/edges.rs` | test | 1018 |
| history | `examples/physics_baseline.rs` | example | 19 |
| views | `src/view.rs` | src | 1218 |
| views | `src/around.rs` | src | 25 |
| views | `src/sim/presentation.rs` | src | 158 |
| views | `src/tests/rig.rs` | test | 262 |
| views | `src/tests/present_reset.rs` | test | 47 |
| views | `src/tests/present_transaction.rs` | test | 474 |
| views | `tests/lens_validation.rs` | test | 138 |
| views | `tests/render.rs` | test | 688 |
| views | `tests/rig.rs` | test | 9 |
| views | `tests/rig/rig.rs` | test | 170 |
| views | `tests/rig/rig_fixes.rs` | test | 466 |
| views | `tests/rig_fixes.rs` | test | 9 |
| views | `tests/view_machine.rs` | test | 193 |
| views | `tests/view_resize.rs` | test | 78 |
| saves | `src/save.rs` | src | 957 |
| saves | `src/save/migration.rs` | src | 915 |
| saves | `src/save/adopt.rs` | src | 138 |
| saves | `tests/save/resource_work.rs` | test | 191 |
| saves | `tests/save_loading.rs` | test | 337 |
| saves | `tests/save_evolution_017.rs` | test | 650 |
| saves | `tests/inspect.rs` | test | 69 |
| archives | `src/save/autosave.rs` | src | 863 |
| archives | `src/save/autosave/assemble.rs` | src | 241 |
| archives | `src/save/autosave/format.rs` | src | 498 |
| archives | `src/save/frozen.rs` | src | 411 |
| archives | `tests/autosave_019.rs` | test | 657 |
| archives | `tests/frozen_snapshot_018.rs` | test | 270 |
| tools | `src/diff.rs` | src | 623 |
| tools | `src/order.rs` | src | 66 |
| tools | `src/warn.rs` | src | 144 |
| tools | `src/watch.rs` | src | 262 |
| tools | `src/why.rs` | src | 117 |
| tools | `tests/content_difference.rs` | test | 129 |
| tools | `tests/tools.rs` | test | 1340 |
| integration | `src/lib.rs` | src | 485 |
| integration | `tests/games/mod.rs` | test | 361 |
| integration | `tests/measure_lists.rs` | test | 88 |
| integration | `tests/slice.rs` | test | 1321 |
| integration | `tests/suite.rs` | test | 137 |

## Shared K interfaces after Update 6

[SEAMS.tsv](SEAMS.tsv) ranks Rust-held values and operations by the full
size of their waiting rows. A file can wait on several providers. Count
its lines once within a seam and once across the union. The totals use
the inventory above, including the final empty line. The first inventory
used every landed coverage ledger, the group notes, Content's blocker
file and the corresponding declarations in the pinned Rust source.
Tools and Integration joined at 2eb275736a. All 19 group ledgers now
contribute to the inventory. No path awaits a ledger. Check the current table with
`python3 oracle/ledger.py --groups | python3 oracle/seams.py`.

An open entry needs a K provider. Published means consumers can import
a tested contract for the documented specialization. Adopted means a
consumer has replaced the corresponding Rust work and checked the result.
Remove a waiting path only when its work has actually moved. A publication
does not promote a coverage row. See [NEEDS.md](NEEDS.md) for other
crates' providers. Keep types.lsrk and each published layout fixed.
