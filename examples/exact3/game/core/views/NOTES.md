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
The live adapter now issues and compares GcAnchorRevision tokens from a
single non-rewinding issuer.

### View through 2eb275736a

* The adapter imports shared/rigslot.lsrk and binds the supplied Counter
  and InsetRig definitions in a separate registered game. Private test
  modules stay unchanged. Please provide producer registrations for the
  remaining concrete games, including arbitrary Read access, mutable
  downcasts, clone observations, failure and release. A slot tag alone
  cannot transport those values. The three closed tags have no hook
  for a game-defined callback or its panic.
* GcKeyHead now owns complete keys across RowKey clones, logs and
  detached reads. The ABI still requires a contiguous projection for
  gc_owner_instance, gc_owner_ordered_ordinal and callers borrowing
  &[u8]. Please let GcRenderOwner and the ordinal reader borrow a
  GcKeyHead plus pages, with comparison and release against the same
  claim. The current GcOverlayRoot uses a u32 pool and a single
  i32::MAX-bounded native slice per key. A pooled row may outlive its
  declaration. A fresh identity per fragment would give wrong equality.
* GcViewsReading uses a private GcRenderRead per attached view. It owns
  current and prior frame words and the immutable overlay for one
  ticket. The closed projection is returned before retirement. For an
  external renderer, expose the live Sim read identity and generation,
  the borrowed indexed owner with change lifetime, arbitrary Look
  codecs and bake, and a typed producer replacing Run. Open typed
  references still require the original Rust storage. The Rust removal
  sentinel uses birth zero, so we pass the outgoing nonzero birth to
  gc_overlay_event before forgetting that row.

### Presentation through 2eb275736a

GcProofStream now captures physical rows, dependency records, breaks
and group turns in separate bounded loans. No further change to
scopeloans is needed for that transport. The remaining producer needs
the real Read and game Calls for both proof passes, lossless open
Erased values and their fallible clone and release, and the sparse
scope-to-stage mapping with typed lists. The supplied snapshot header
represents absent settings and zero faults. The application still
needs typed scope storage, LookRows and bake on every branch. The
read root and registration requests for View above also apply to
Sim::visit.

The following requests concern general game support beyond the
closed contracts in [SEAMS.tsv](../SEAMS.tsv).

* Looks still needs the producer's bake operation and storage for open values. The
  owner must retain the producer's clone, comparison and release
  semantics. A comparison can unwind after earlier rows become visible.
  Keep the committed camera across retry as observed by
  overlay_retry_keeps_the_completed_rig_step.
* The detached read bank is now supplied by shared/proof.lsrk.
  The remaining frame operations are detailed below.
* The game owner needs typed present and view operations for Calls
  and a RigSlot specialization per game, including factory, mutable
  access, clone, step, reframe, cut and release. A compile-time
  operation parameter works for closed bodies. A live slot can come
  from any consumer and must be retained for later calls. See
  [the slot probe](repro/view.lsrk).

### Live and detached presentation through 9103dc16d5

Views consumes shared/breaks.lsrk with the lead's break_ops. The
single world session owns the old Epochs index and the live rows.
The hierarchy request list stays separate. The proof takes an
independent preview before the live pass. Each native publication
site takes the live list through the same K transfer function.
A reset drops the owner. The duplicate seed writes directly past
the index, as it does with the original vector. This is a scratch
integration of the unmodified Tree provider and Frames consumers.
Please expose a single common session to all three groups at the
final join. Transfers above i32::MAX elements need page loans with
commit after the last page. Draining individual pages early would
lose notifications on a short transfer.

For sim/presentation.rs both branches and the view now read
through the same held directory. A missing directory still needs
the game's static bake. Please publish the typed listing and bake
provider and the real staged group operations described below.
GcHeldDirectory supplies immutable reads, without typed world
publication, game execution, or a representation of arbitrary
Authored values. The previous request for a scalar LookRows
lookup is satisfied.

### ViewTick held directory through 9103dc16d5

Views imports GcHeldRow and GcHeldDirectory with gc_held_empty,
gc_held_set and gc_held_get from shared/held.lsrk. The active
LookRows loan lasts through the view call. Style has a registered
u32 conversion. K returns an index into a typed loan for other
rows. Concrete type tokens belong to the directory and zero means
the type was absent. The failed lookup sentinel is checked in K.

For view.rs please supply a producer-specific bridge from an open
LookRow to owned fields and back with its real Clone behavior.
The directory cannot reconstruct arbitrary T from an index. The
read-only LookBake supplies sorted hashed IDs and encoded bytes,
without spellings or typed values. The general fallback still
needs the listing, decoder and canonical row schema. Frames still
uses the input Held projection to compute invalidations. Share its
completed loan with Views once the native group session is joined.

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

### Detached presentation through aa4e82d684

Views imports GcProofSnapshot, gc_proof_empty, gc_proof_snapshot
and gc_proof_retire from shared/proof.lsrk in snapshot.lsrk. The
private bank carries the pending entity notifications, clocks,
sequence and restart flags, stage and epoch per scope, masks and
tagged reads for each scope and the outside reader. The detached
consumer has its own cursor. K returns absent settings and zero
faults. The retained scalar claims include hidden previous boxes.
The owner unpins all captured references before unwinding box claims.

For src/sim/presentation.rs the typed frame provider still needs
the following operations.

* Please lend the live and detached PreparedMap and sparse scope
  roots together with staging, group order, user directories,
  declaration keys and publication epochs to the Frames driver.
  GcProofSnapshot takes a flat four-word read bank. It cannot
  publish changes into the real game's typed groups. The adapter
  still projects group shape and concrete keys and clones the
  PreparedMap of readers. No independent map update is staged in
  Views. The shared banks and meter belong at the point where
  Frames mutates that directory.
* Supply the concrete current and previous Erased types with
  their clone, release and equality callbacks, plus the borrowed
  Indexed layout, projection and log. The current K comparison
  resolves the registered Token by type and word, and requests
  game equality for open payloads only after comparing keys and
  changed serials. An open operation may panic or observe its own
  history. A numeric slot alone cannot implement that callback.
* Supply the real game Read, producer, open values and bake loans
  on each branch. The current tag 4 only handles resize. See the
  [scope probe](repro/presentation.lsrk).

### Instance, typed read and Scene providers through 03cc742837

* For src/view.rs each overlay now interns a canonical scope and key
  in an independent pool and orders it with gc_instance_order. The
  shared overlay root now owns its read index and notices. The current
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
  effects, including refusal and panic state. The typed loan and bake requests above still apply.

## Compiler 335a4d45

World's two dense declarations are distinct again. Both participate
in the integrated library. The merged 208-source baseline and the
211-source join with Views changes checked with zero diagnostics.
The Tree report probe now supplies a boolean current-node flag.
The adapter traces gc_tree_tick and gc_tree_report. Tree still owns
propagation. Views owns the proof order, the audit cursor and both
finding payloads, and decides whether each visit steps a rig.
