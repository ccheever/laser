# Exact core ownership and parallel work

The lead (A) is the sole writer of `types.lsrk`, this plan, the public
interface inventory and the merged coverage table. Each other writer owns
a directory named for its group below, including its tests, oracle and
coverage rows. Send changes to common types to the lead. Merge evidence by
Rust path, never by adding totals. A type declaration alone earns no file
completion. The pin and the counting convention are in the README.

## Build and call contract

Join `types.lsrk` first, then the required groups in the order below,
then tests in scratch. Use the same order within a group on both targets.
Use the joined source for full builds. Keep host pointers out of K. Top-level names start with `Core`,
`core_` or `CORE_`, with the harness-required `test_core_` exception.
Use the inventory spelling for public names and include the group name
in private helpers. Each writer can run a standalone test against the
shared file and a K fixture for a later consumer. Keep those fixtures
out of the shipping join. A group owns the functions implementing the
methods defined in its Rust files, even for an impl on another type.

The integrated writer is a single K `CoreSession`. Its fields contain the
per-group state records and arenas. Use free functions with explicit `edit`
loans for cross-group calls. An independent owner like `CoreWindow2D` may
also live alone. Do not require nested owner calls, a retained slice or a
closure that survives a yield. A caller supplies immutable rows and a
checked command tag for a callback. Suspend by saving an owned cursor and
generation, then validate them on resume. The host supplies input, external
driver results, polling and output sinks. No host model makes core decisions.

| Shared definition in types.lsrk | Representation and use |
|---|---|
| CoreSlotId, CoreOptionalSlot, CoreRange, CoreSpan | slot and generation are u32, packed with generation high. Absence is explicit. Half-open logical ranges and offset/count views refer to one named owner. |
| CoreFault, CoreFaultKind, CoreLayoutRefusalKey, CoreRefusalCause, CoreVerdict, CoreDoorVerdict | K sums for closed tags, records for associated data. Zero scalar status is success, 1..20 follow CoreFault order, 21..34 are LayoutRefused plus the wire key. Keep door, invalid plan and admission failures distinct. |
| CoreRevision, CoreDedupStamp, CoreTouchStamp, CoreLimits, CoreTurnRecord, CoreWatermark | u64 clocks and u32 counts. Preimages are scoped to a stamp and watermark. A reservation is spent even on a refused admitted turn. |
| CoreScopeId, CoreOwnerKind, CoreCapabilityClass, CoreCapabilityRecord, CoreCompletion, CoreSessionLifecycle | Keep the issuing session, slot, generation, owner, scope, class and optional u64 sequence. Recheck all before settling. |
| CoreCellId, CoreDemandValue, CoreRootKind, CoreTurnPhase, CoreSample, CoreVmBudget | Demand IDs index a session, distinct from u64 viewport IDs. Typed integer or boolean sample, revision, phase and explicit budgets. |
| CoreReceiptBase, CoreSceneBase, CoreChildSplice, CoreD2Splice, CoreText | Source version and schema belong to a collection. Epoch and frozen base belong to the scene. Inserted spans name retained IDs. Text names an owned pool entry. |
| CoreLayoutKind, CoreRect, CoreConstraints, CoreMeasurement, CoreScrollBounds, CoreLayoutDelta | Signed 1/64 coordinates and presence flags. Pass resolved geometry between solver, session and publication without a borrow into a prior turn. |
| CoreProgress, CoreTableCounters | Status, completed and remaining work travel together. The release join omits sampler storage. |

Other types are local to the group defining them. Check u16 ranges on
widened inputs, use u64 byte totals, u32 lengths and indices, and validate
UTF-8 at acceptance. Check capacity before changing live state. Discard
unpublished work after a trap and mark its charge unknown. A named option
can contain every bit pattern of the wrapped integer. Private free lists
may use a sentinel outside the allocator's legal slot range.

### Native record imports

For a standalone native group with scalar or slice calls and only flat
data, generate a sibling module from the single shared source.

```sh
python3 "$CORE/oracle/imports.py" --schema "$OUT/fields.lsrk"
```

Copy your consumer files beside it in scratch and use
`from "fields.lsrk" import CoreSlotId, CoreSpan` in each consumer
needing those records. The projection preserves names, field order
and widths. Never republish a private invariant in the group API.
Build this native graph without an explicit target. The aggregate
join removes those schema imports and uses `types.lsrk` once. The
import trial in `oracle/imports.py` checks every declaration and
two independent users of the flat records. The fonts join brings the
schema to 84 records, of which 32 use only fixed-width integers. Nested and tagged
values, record-valued calls and explicit target builds still need
the full join.

## Order and interfaces

Read each row as a dependency for integration. Independent groups in a
wave can proceed together. Split cyclic Rust references at the indicated
prepare/commit or event boundary. A downstream test needs the full join
before claiming integration. The lead supplies the common records before
the remaining work in wave 1.

| Wave and group | Inputs and K interface to downstream groups | Writer and lifetime |
|---|---|---|
| 1 A lead | `core_slot_id_initial(slot)`, `core_slot_id_bits(id)`, status conversion, slot allocate/recycle/quarantine/advance_ack, paged get/insert/remove, table count/read, action argument/write/held_bits, window new/scroll_step/cell_id | Slot allocator writes page heads, free stack, waiting FIFO and mount stack. Save undo before edits. Ack permits reuse. Action names are copied. Each independent viewport publishes its own ordered delta. |
| 1 B storage | A types. Pool put/retain/take/release by handle, Directory get/put/remove/iter by u64, Ordered range/insert/remove by specialized key | Storage manages page occupancy and reference counts. Retain immutable roots for snapshots, copy the changed path, drain references at last release. |
| 1 E1 fonts | A types. Named style lookup, font_size/em_length, literal value and typography helpers. Emit local K schema rows from the pinned input tables | Fonts own immutable data and resolution. E provides operand types, J owns per-session readers. No Rust build script in K. |
| 1 C storage | B directory. KeyedIndex lookup/insert/erase, ByteTable copy/update/encode_delta, BinaryCodec validate/encode/decode and RecordView field cursor | Codec owns keys, collision buckets, row alignment and free list. Validate the entire record before field delivery. |
| 2 D order | A IDs, B storage. CountedOrderTree rank/select/move_to_post_removal and ChildOrder, PendingSplices, coalesce_splices | Order owns blocks, locators, spans and old roots. Source and rendered counts stay separate. Freeze retains a base until acknowledgement. |
| 2 E style | E1. StyleIr compile/validate/decode_bounded/encode, selector subscriptions and StyleSite update, computed styles | Style owns rules and token walks. Install only validated programs. Share immutable rules. J applies changes and restores subscriptions. E also joins C for shipped_ir. |
| 2 F protocol | A slots, B pool. CompletionDoor issue/validate/cancel/finish, TxnJournal mark/before/replay_step/reset_step, PreAdmissionReserve reserve/finish/forget | Door owns ticket recycling, status holds and sequence. Journal owns ordered undo tags and typed preimage indexes supplied by the state writers. M dispatches undo in reverse. F retains completed protocol records independently of scratch. |
| 3 J1 geometry | E and E1. LayoutEnv validation, point units, text receipts, layout eligibility and LayoutDriver commands/replies | Geometry owns canonical conversion and refusal keys. Driver owns solver candidates until commit or rollback and the retirement cursor thereafter. |
| 3 I fields | B, E. Properties apply, publish_selected, column link/value/write and section encoding | Property storage owns pooled fields, optional sections and column sets. M stages against a candidate and releases replaced handles. |
| 3 G geometry | A action codes, E, J1 admission. PlanLoader load, opcode tables, checked_divide, MiniPlan execute, layout compiler | VM owns constants, code, call and operand stacks. Charge per instruction. Emit mounts in order to M. Invalid plans publish nothing. |
| 4 H demand | F clocks and undo, G division. DemandGraph source/derive/pull, Bindings stage/install, ViewQuery, settle_demand and commit_demand | Demand owns graph, reader edges, roots and phase overlay. Stage both directions before publication. Undo first touches and reset on refused evaluation. Emit text binding writes to M. |
| 4 J layout | F, I, J1. LayoutSeam begin/mount/restyle/flush/output/commit/rollback, session inputs and driver retirement | Layout owns links, inherited readers, measured runs, candidate rows and kept styles. M feeds text and ordered changes. J releases driver resources only after retirement. |
| 5 K scene | B, D, I, J. ReaderProjection get/walk, Pending compose, Scene take/ack/republish_whole, SceneDelta encode, HostPublication settle, Names and Navigation | Scene owns reader and dirty roots, original handles, name indexes and one frozen prefix. Retain snapshots. Ack only the outstanding epoch before advancing A. |
| 5 L keyed | C, D, F, H, J. KeyedCollection apply/replace, rows, Instances patch, declaration reconciliation and schedule | Collections own receipts, children, occurrences, local frames and indexes. Validate base before moving. Journal prior roots. M stages layout edits and installs the completed order. |
| 6 M session | All earlier groups. CoreSession new/turn/deliver/boot/reload, Turn staging, Document enter, window queue/apply, stepped poll/cancel | Single session writer owns scratch, draft text, document scope, queues, effects, timers and publication. See settlement below. |
| 7 N isolation | M. SubArenaTable register/run_turn/evict_checked/advance_ack and PoisonLedger load/save | Optional owner journals quota debits, slot positions and batch quarantine. Count waiting slots until ack and retain poison ledger across restart. |
| 8 O laws | Whole join. Translate generated traces, byte judge, law seeds and dependency probes | Independent host model owns expected presented bytes and clocks only. Keep the fault injection outside production K. |

M checks writer, document and epoch, reserves outcome and clocks, opens
the journal and solver, runs the action against the prior reader, settles
demand and flushes layout. Prepare reader, suffix and outbox capacity
before ticket settlement. Commit solver and demand, swap only a changed
head, release effects and timers, then reset. On refusal replay inverses,
roll back the solver, discard pending roots, finish the refusal in reserved
storage and unlock. Cancellation at a stepped checkpoint must also unwind
the guard. Do not drop a prior unpublished suffix or advance a quiet head.

## File assignment

[GROUPS.tsv](GROUPS.tsv) is the launcher manifest in build order.
The 15 directories retain the inventory IDs below. B and C share
`storage/` with B first. J1 and G share `geometry/` with J1 first.
The completed 770-line A assignment keeps its existing directory.
All other assignments span 1,462 to 4,871 lines.
The lead owns the completed storage assignment, the prerequisite with
the most direct consumers. See [storage/NOTES.md](storage/NOTES.md)
for the callable interfaces. Group state records staffing. The CSV tracks proof and
partial implementations separately.

All groups can start now with the frozen records and oracle harvesting.
The needs column orders the production join. It does not delay a group
that can test its own functions against the shared interface. Do not
import private fixtures into the join. Keep group production K files
directly in the group directory and list them in dependency order in
`join.txt`, one relative path per line. Without a list the lead takes
top-level K sources in lexical order, excluding test files. Place
harness code under `oracle/`. Keep a local `check.sh`, `coverage.csv`
and `NOTES.md`. Request a shared change under `## For the lead`.
Check [LEAD-NOTES.md](LEAD-NOTES.md) on each merge for answers.

Paths are relative to `engine/core`. The 94 rows in coverage.csv use the
same group IDs. The source of a shared declaration stays assigned to the
writer of its remaining behavior. For instance A defines CoreFault and M
owns lib.rs. Keep each joined input under 1,501 lines.

| Group and directory | Brief lines | Rust files including tests and build inputs |
|---|---:|---|
| A lead | 770 | `src/slot.rs`, `src/table_work.rs`, `src/vm/action.rs`, `src/window2d.rs`, `tests/window2d.rs` |
| B+C storage | 1,462 | `src/shared.rs`, `src/directory.rs`, `src/ordered.rs`, `src/codec.rs` |
| E1 fonts | 1,581 | `build.rs`, `src/style_ir/face.rs`, `src/style_ir/literal.rs`, `src/style_ir/named.rs`, `src/style_ir/range.rs`, `src/style_ir/typography.rs` |
| D order | 1,855 | `src/order_tree.rs`, `src/order_tree/storage.rs`, `src/splices.rs` |
| E style | 3,505 | `src/style_ir.rs`, `src/style_ir/admitted.rs`, `src/style_ir/compute.rs`, `src/style_ir/tokens.rs`, `src/style_ir/wire.rs`, `src/style_ir/border_tests.rs`, `tests/shipped_ir.rs` |
| F protocol | 2,083 | `src/journal.rs`, `src/door.rs`, `tests/door_schedules.rs`, `tests/door_schedules/subject.rs` |
| J1+G geometry | 3,040 | `src/layout_seam/driver.rs`, `src/layout_seam/eligibility.rs`, `src/layout_seam/env.rs`, `src/layout_seam/kind.rs`, `src/layout_seam/points.rs`, `tests/layout_seam/font_range.rs`, `tests/layout_seam/limits.rs`, `src/vm.rs`, `src/vm/dispatch.rs`, `src/vm/layout.rs`, `src/vm/loader.rs`, `tests/support/interim_plan.rs`, `examples/text_plan_size.rs` |
| I fields | 1,477 | `src/scene_delta_columns.rs`, `src/scene_delta_properties.rs`, `src/scene_delta_styles.rs`, `tests/columns.rs` |
| H demand | 2,533 | `src/demand.rs`, `src/demand/bindings.rs`, `src/demand/edges.rs`, `src/demand/phases.rs`, `tests/demand_phases.rs`, `tests/demand_phases/seeds.rs` |
| J layout | 4,871 | `src/layout_seam.rs`, `src/layout_seam/inheritance.rs`, `src/layout_seam/insets.rs`, `src/layout_seam/runs.rs`, `src/layout_seam/session.rs`, `src/layout_seam/tests.rs`, `tests/layout_seam.rs`, `tests/layout_seam/seeds.rs` |
| K scene | 3,215 | `src/scene_delta.rs`, `src/scene_delta_host.rs`, `src/scene_names.rs`, `src/scene_names/navigation.rs`, `src/scene_names/navigation/tests.rs`, `tests/scene_delta.rs`, `tests/cost_controls.rs` |
| L keyed | 4,147 | `src/keyed.rs`, `src/keyed/children.rs`, `src/keyed/instances.rs`, `src/keyed/replace.rs`, `src/keyed/schedule.rs`, `src/keyed/text.rs`, `src/keyed/tree.rs`, `src/keyed/tree_tests.rs`, `tests/keyed/support.rs`, `tests/keyed_receipts.rs`, `tests/support/notes.rs`, `tests/order_allocation.rs` |
| M session | 3,891 | `src/lib.rs`, `src/document.rs`, `src/stepped.rs`, `src/window.rs`, `tests/slot_identity.rs`, `tests/txn_refusal.rs`, `tests/txn_refusal/support.rs`, `tests/release_observation/check.rs` |
| N isolation | 1,547 | `src/sub_arena.rs`, `tests/sub_arena.rs` |
| O laws | 3,651 | `tests/turn_laws.rs`, `tests/turn_laws/generator.rs`, `tests/turn_laws/host.rs`, `tests/turn_laws/seeded.rs`, `tests/dep_gate.rs` |

## Frozen join contract

The common file is **types.lsrk**. The first 80 records and 27 sums
retain their original layout. The lead appends new shared definitions.
Its spellings, field order, status numbers and tag order govern the join.
Each writer joins this same file once. Keep implementation-private rows
in their group. No group duplicates or edits a shared type. Cross-owner
private storage travels as a CoreRoot and is resolved by the owning
group. Pass immutable batches as CoreSpan plus their arena. Type-only
rows in coverage are conservative partial work until algorithms land.

- The allocator lends CoreSlotAllocator, Arena[CoreMeta] and
  Arena[CoreSlotUndo] to slot functions. CoreHeads uses CORE_NO_SLOT.
  Journal marks capture the prior undo length. F and M restore to that
  length in reverse and discard preimages on commit. Pooling wide values
  outside CoreColumnCell preserves its u64 payload.
- C lends a CoreTypeDesc, CoreFieldDesc sequence and byte storage. L
  consumes CoreRowSchema and CoreScalar. Receipt and splice edits use
  their distinct tags. The operation decides which payload fields apply.
- E and E1 exchange CoreStylePropId, CoreBodyFont, CoreFontStart,
  CoreTextPresentation and CoreTypographyRows. G passes CoreLayoutDescriptor.
  J reads a pool root for the style, then sends CoreLayoutDelta through
  the driver and CoreLayoutOutput plus CoreExtended to K.
- K publishes CoreTextNode snapshots and CorePublishedRevision roots.
  M owns CoreSplitSites spans and CoreTimeWrite views. A reader must hold
  the root for every projection it keeps. N supplies CoreSubArenaId.
- A keeps the two-axis owner independent of M's one-dimensional window.
  The two paths only share value types. Action faults keep evaluator
  payload identity separate from UTF-8 bytes owned by K.

### Parallel evidence

Harvest Rust vectors before implementing new behavior. Keep the unmodified
tests as the oracle. Each group contributes a deterministic vector writer,
K replay, mutations and verification commands under its own directory.
Mark a test replayed only after every case runs through K. Keep the existing
window test translation. The lead merges rows and the root check.sh
runs the joined checks. Rung 3 requires the original suite and a real
dependent through an adapter. No group can claim it from a local driver.
