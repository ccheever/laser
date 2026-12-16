# Views

The aggregate supplies the frozen types, Data text functions, World's
Store statistics, Looks, History and Frames. The standalone prelude
projects the same History frame and Frames revision decisions. For
advance, lend five zero u64 words and dispatch each returned effect
until Done. Preserve both the edit and index loans from declare to
apply, with two index words per declared row. On an interrupted
comparison, keep the already completed shot and step clock. On a
failed first attachment, keep configuration incomplete.

## For the lead

The frozen declarations need no edits. Keep GcSize, GcInsets, GcRect,
GcSettings and GcTick in the common fields provider. The anchor import
test uses GcRect from oracle/imports.py. Keep Lens, Camera and Shot in
the ordered join for their sum types. Views owns GcViewsTimeline and
the typed anchor pages. The portable specialization uses a single
GcViewsIssuer per session. A session owner must supply distinct anchor
revisions even for separately constructed views with the same ViewId.
The live adapter still lends the Arc identity comparison.

The following requests concern general game support beyond the
closed contracts in [SEAMS.tsv](../SEAMS.tsv).

* Looks needs a LookRows loan with the
  producer's bake operation and storage for open values. The
  owner must retain the producer's clone, comparison and release
  semantics. A comparison can unwind after earlier rows become visible.
  Keep the committed camera across retry as observed by
  overlay_retry_keeps_the_completed_rig_step.
* Frames needs a detached proof snapshot of the live Looks and
  Scopes, retaining storage layout, clearing settings and proof
  faults, capturing PendingBreaks before publication and returning
  the first differing owner and look id through first_unlike. The
  immutable GcPresent banks do not expose this loan. See
  [the scope probe](repro/presentation.lsrk).
* The game owner needs typed present and view operations for Calls
  and a RigSlot specialization per game, including factory, mutable
  access, clone, step, reframe, cut and release. A compile-time
  operation parameter works for closed bodies. A live slot can come
  from any consumer and must be retained for later calls. See
  [the slot probe](repro/view.lsrk).

### Published look providers on 3dfd1fda9d

Views now imports the lead's buffer, box, equality and declaration
providers in layer.lsrk. The native owner is separate from the flat
join per PLAN. It uses the same visibility projection as the lead.
For a closed word, gc_decl_prepare already compares the old claim
with gc_look_same and stages its own candidate. Calling gc_buffer_stage
in addition would acquire a redundant claim. Each View has a distinct
pool. The host supplies the birth of the projected RowKey as the
stable ID inside that namespace.

The open path still needs a way to lend
typed references from the K table to row, changes and instances.
General LookValue::as_any and Look::until remain open. A lossless scalar
projection must come from the producer. A Look bound alone supplies
neither bits nor an inverse. The Rc and Arc inside view_machine's
Overlay cannot use the published Touchy comparison. Its latch is
per object, either operand can independently fail, and the shared
atomic step count must remain observable. Keep the existing private
game type and that comparison on the open path. The current borrowed
Rust index also supplies publication order, logs and restart state
to consumers. Please expose those loans from the common Looks owner.

* For sim/presentation.rs the live scalar snapshot now imports the
  shared buffer and box providers in snapshot.lsrk. The K snapshot
  takes one claim for the borrowed source projection and a second for
  the proof via gc_box_clone. It unwinds through gc_box_clear in
  reverse order. A caller lends current and previous occupied values
  in physical order to preserve storage and holes. The open source,
  the simulation's detached scope table, PendingBreaks, first_unlike
  and the bake and LookRows loans still require a common provider.
  Please expose physical row traversal, including before values and
  holes, and an operation to construct the compatible projection at
  the same slot and birth. The live adapter currently projects the
  borrowed Indexed layout in scratch. Arbitrary Erased payloads need
  a lossless conversion and their own clone, drop and equality rules.

### Instance, typed read and Scene providers through 03cc742837

* For src/view.rs each overlay now interns a canonical scope and key
  in an independent pool and orders it with gc_instance_order. The
  Rust RowKey projection still requires Rc bytes for borrowed queries.
  Please expose the common overlay root and index with a lifetime for
  borrowed owner keys, restart logs and typed references. The current
  producer still stages a Rust Run before the view receives the bytes.
  gc_look_typed supplies closed current and previous words. Open Look
  implementations need the game-specific reversible representation
  or a typed loan carrying the actual producer and its operations.
* The explicit resize Scene binding uses tag 4 of gc_calls_view.
  The original game keeps its Overlay constructor private. The probe
  registers a converter in the same module as the unchanged game.
  A general Calls registry needs the game identity, its concrete look
  codecs and its own camera and rig callbacks. The current tags cannot
  express arbitrary calls to Read, game-defined rig mutation or unwind.
  Please keep the retained camera across a failed callback.

* For src/sim/presentation.rs the resize Scene now dispatches both
  present passes through gc_calls_present. The published tag 4 only
  handles a world with no declarations. Field needs the same live
  GcGameCalls, rows and arguments as setup and tick, plus a separate
  proof frame. Please expose the actual History root and a detached
  Frames loan. A locally reconstructed Field would miss the game's
  real updates. Other games need their own typed producers and scope
  effects, including refusal and panic state. The proof, pending
  breaks and bake requests above still apply.

## Compiler 335a4d45

World's two dense declarations are distinct again. Both participate
in the integrated library. The merged 208-source baseline and the
211-source join with Views changes checked with zero diagnostics.
The Tree report probe now supplies a boolean current-node flag.
The adapter traces gc_tree_tick and gc_tree_report. Tree still owns
propagation. Views owns the proof order, the audit cursor and both
finding payloads, and decides whether each visit steps a rig.

## For the lead on instance key limits

The native owner binding emits a per-slice i32::MAX check on the key
and the returned canonical bytes. The shared GcInstanceKey also uses
one u32-indexed GcPayloadPool. To accept a larger key or a larger
aggregate live set, please expose a paged key claim and an operation
to compare and read its pieces. The scope, key and ordinal must still
have one identity across pieces. Independent chunk interning would
change the order and could alias different complete keys.
