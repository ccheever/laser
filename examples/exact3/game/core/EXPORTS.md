# Stable K interfaces for consumers

Copy the named implementation files unchanged as siblings of the K
entry. Import each record and function from its defining file. The
production manifest is [shared/join](shared/join). Files ending in
`_test.lsrk` are independent consumers. Changes to a published field
layout require a new record name.

## Renderer imports

| Rust type | Vendor files in shared/ | Lines waiting |
| --- | --- | ---: |
| [Owner](#owner-for-gamerender-core) | owner.lsrk, instance.lsrk, payload.lsrk | 6,010 |
| [Sim](#sim-read-transaction-for-gamerender-core) | simread.lsrk | 3,967 |
| [Camera](#camera-for-gamerender-core) | camera.lsrk | 3,966 |
| [LookChange](#lookchange-and-looks-row-for-gamerender-core) | change.lsrk, simread.lsrk, owner.lsrk, instance.lsrk, payload.lsrk, look_buffer.lsrk, boxes.lsrk, typed.lsrk | 3,137 |

These four interfaces use the original declarations checked in
[renderer.tsv](oracle/renderer.tsv). Keep the instance claim live
while borrowing its scoped owner. See each linked section for
construction, validation and retirement.

## Immutable look values

[shared/look_buffer.lsrk](shared/look_buffer.lsrk) holds lossless one-word
look values for closed games. The look ID distinguishes concrete types.
Equality within a type must be bit equality. Use a different provider for
custom comparison, destruction, deadlines, pointers or captured code.
A token names one slot of one pool. Never exchange it across pools.

| Name | Contract |
|---|---|
| `GcLookBuffer` | `look, value, claims: u64`, then `generation, next: u32`. Read only when claims are positive. |
| `GcLookPool` | `free, limit: u32`. Keep this header with one initially empty `Arena[GcLookBuffer]`. |
| `gc_buffer_new(limit)` | Set the maximum physical slots. The arena also has its own byte budget. |
| `gc_buffer_put(edit pool, edit rows, look, value)` | Acquire a new row with one claim. Zero indicates refusal. |
| `gc_buffer_find(edit rows, token)` | Return a copy. Invalid and stale tokens return zero claims. |
| `gc_buffer_retain(edit rows, token)` | Add one claim unless stale or saturated. |
| `gc_buffer_release(edit pool, edit rows, token)` | Drop one claim. Retire a slot after its final generation. A stale release returns false. |
| `gc_buffer_stage(edit pool, edit rows, current, look, value)` | Zero current means an insertion. An equal value borrows the current claim. A new token transfers one candidate claim. Stale and wrong-type hints return zero. |

Keep `rows.len <= pool.limit`. Tokens pack a nonzero generation in the
upper 32 bits and the physical slot below it. Different allocations can
hold equal values. Compare a replacement against its own current token.
Before publication release only fresh candidates on abort. After commit
release the old tokens once no reader can observe them. Keep one claim
for each retained previous value. See [the import tests](shared/look_test.lsrk)
and [World's Shown producer](world/dense/ordinary.lsrk).

## Decoded game arguments

[shared/arguments.lsrk](shared/arguments.lsrk) holds the argument state
of one closed game. Its payload is a lossless u64 plus a pause flag.
Decode and validate before enqueueing. Use separate roots for different
games and never put a host address in the value word.

| Name | Contract |
|---|---|
| `GcQueuedArgs` | `tick, value: u64`, then `paused: bool`. |
| `GcArgumentState` | `setup, current: GcQueuedArgs`, then `count, limit: u32`. The first count rows are live. |
| `GcArgumentPreview` | `due: u32`, then `paused, folded: bool`. |
| `gc_args_new(value, paused, limit)` | Initialize both setup and current. Pair the returned header with an empty `Arena[GcQueuedArgs]`. |
| `gc_args_insert(edit state, edit rows, now, tick, value, paused)` | Return the stable insertion rank among arguments only. Past tick, full queue or allocation refusal returns u32 maximum and leaves the queue unchanged. |
| `gc_args_at(state, edit rows, index, edit result)` | Copy one live row. A missing index returns false and leaves result intact. |
| `gc_args_preview(state, edit rows, now, folded)` | Inspect all due entries. The last flag determines pause. Any intervening pause latches folded. |
| `gc_args_admit(edit state, edit rows, now, due)` | Require an unpaused tick and the exact number of due argument events. Transfer the final value and compact the suffix once. |
| `gc_args_copy(source, edit rows, edit target, edit spare)` | Copy to a distinct root. Keep the destination limit. A refusal may reserve spare capacity but preserves live values and the header. |

Keep `count <= rows.len` and `count <= limit`. The arena can retain
unused slots. Read only the live prefix. The caller owns the game clock
and coordinates input and argument publication. The module supplies
decoded storage. Codecs, wire evolution and application callbacks have
separate providers.

## Closed look comparisons

Import `GcLookBuffer` from [shared/look_buffer.lsrk](shared/look_buffer.lsrk)
and `GcLookRule`, `gc_look_rule` and `gc_look_same` from
[shared/equality.lsrk](shared/equality.lsrk).
The rule holds `kind: u32` and `armed: bool`. Initialize it with
`gc_look_rule(kind, armed)` once per comparison context.
`gc_look_same(edit rule, before, after)` takes the old buffer first.
Return 0 means different, 1 equal, 2 a comparison failure and 3 an
invalid value or unsupported tag. Missing claims are invalid. Distinct
look IDs compare unequal without invoking a game comparator.

| Kind | Representation and behavior |
|---|---|
| 0 | All 64 bits, exact equality. |
| 1 | f32 bits in the low word. Use IEEE equality, including signed zeros and NaNs. |
| 2 | Compared. The low word holds the value and bit 32 holds the fault flag. Comparing old 1 with incoming flagged 2 fails. |
| 3 | Allocated. Every pair of this type compares equal. |
| 4 | Fragile. The low word holds the value. Ignore the high copy number. |
| 5 | Touchy. Compare u32 values. Consume the armed flag on the first failure, including when a publication is retried. |

These cases call named K operations selected by a stored tag. For
custom equality use gc_buffer_put to hold the candidate and call
gc_look_same before publishing it. A token comparison or the scalar
gc_buffer_stage fast path would skip observable effects.

## Typed look boxes

Import GcLookPool and GcLookBuffer from
[shared/look_buffer.lsrk](shared/look_buffer.lsrk). The remaining
declarations below come from [shared/boxes.lsrk](shared/boxes.lsrk).
The lifetime tag is independent of the comparison tag.

| Name | Contract |
|---|---|
| `GcLookBox` | `look, token, serial: u64`. A token of zero is a typed empty box. The serial belongs to this copy. |
| `GcLookLife` | `kind, remaining: u32`, `next: u64`, `armed: bool`, `value, serial: u32`. Keep one control per game trace. |
| `gc_box_life(kind)` | Zero the counters and latch. Tags 0 through 3 select plain, Brittle, Fragile and Allocated. |
| `gc_box_empty(look)` | Create the typed empty value. |
| `gc_box_fill(edit pool, edit rows, edit box, value)` | Install the first claim into an empty box. Return false on refusal. |
| `gc_box_clone(edit life, edit rows, source, edit dst)` | Clone into a same-type empty destination. An empty source never calls the game. A failure leaves the destination empty. |
| `gc_box_clear(edit life, edit pool, edit rows, edit box, edit trace)` | Release the claim. An Allocated destructor records its serial in `Arena[u64]`. A failing destructor consumes the value before the caller handles failure. |

Clone and clear return 1 for success, 2 for a game failure, 3 for
invalid state and 4 for exhaustion. A Brittle clone fails whenever
the value is present. For Fragile use a u32 payload. A positive
remaining countdown fails the clone that reaches zero. Arm a drop
with the matching payload and copy serial. Allocated copies share
the allocation and receive successive serials. The next armed
cleanup consumes its latch. On trace exhaustion retry without
discarding the claim.

## Owned resource bytes

[shared/payload.lsrk](shared/payload.lsrk) stores closed resource
types whose complete value is a byte sequence with ordinary copy and
drop semantics. The owner selects a stable kind for each type. These
are in-memory values, independent of the Data wire format. A resource
with no bytes can still be present. Keep the two arenas and records
inside K for the lifetime of the histories that share them.

| Name | Contract |
|---|---|
| GcPayload | Kind, slot and generation. Generation zero means absent. Each present root owns one claim. Assignment moves a claim. |
| GcPayloadCell | Kind, claim count, generation, byte offset and size. Reacquire after release. |
| GcPayloadPool | Bytes in use and byte limit. Pair with one Arena[GcPayloadCell] and one Arena[u8]. |
| gc_payload_pool, gc_payload_empty | Create pool state and a typed absent root. |
| gc_payload_put | Copy a slice into a fresh allocation for an absent root. Stage a replacement in a separate empty root. |
| gc_payload_find, gc_payload_read | Check type and generation. Missing and stale roots give zero claims. Read requires an exact-sized destination. |
| gc_payload_share | Acquire a claim in a typed empty destination. An absent source leaves it empty. |
| gc_payload_write | Write one byte, detaching from captures on first write even when the value is equal. |
| gc_payload_restore | Return 0 on failure, 1 for the same identity and 2 for replacement. Move the old value into the empty held root for deferred release. |
| gc_payload_release | Drop a claim and empty the root. The final claim compacts the live byte prefix. Header slots recycle up to the last generation. |

Start the arenas empty. Keep the live byte count within the limit.
A failed reservation can increase spare capacity and leaves every live
claim and byte intact. Do not mix pools. The kind and handle are internal
to the game. World owns the borrow, marks, content policy and digest.

## Staged look declarations

Import [declaration.lsrk](shared/declaration.lsrk) with its siblings
look_buffer, boxes and equality. One table stores one published
value per owner and look. The game supplies a stable owner ID for the
entity or interned instance and one registered comparison and lifetime
policy for each look. Changing those policies would invalidate claims.

| Name | Contract |
|---|---|
| GcLookSlot | Holds the current and previous boxes, owner, birth, last change serial and reservation flag. Zero birth denotes an unpublished slot. |
| GcResolved | Carries physical slot, birth, added and changed flags, comparison and spare box. Comparison is 0 for no previous value, 1 for equal and 2 for different. |
| GcDeclaration | A stable owner with staged value, resolution and preparation state. Store in a K arena and move the row back after an edit. |
| gc_decl_new | Create an idle declaration for the given owner and look. |
| GcDeclProbe, gc_decl_probe | Report the matching slot or table length, actual row reads and whether the physical hint matched. |
| gc_decl_find | Check the physical hint, then search by the full key on a miss. Returns the table length for absence. A pending insertion reserves its key. |
| gc_decl_prepare | Return 1 after successful reservation, 2 on game failure, 3 on misuse or conflict and 4 on exhaustion. Requires a nonzero epoch. |
| gc_decl_publish | Commit by moving existing claims. Use a fresh nonzero presentation serial. No callbacks run during commit. |
| gc_decl_clear | Cancel a reservation or retire after publication. Uses the same statuses as gc_box_clear. Retry after an interrupted cleanup. |

Prepare each key once. Keep the table and prepared declarations private
and unchanged from the last successful preparation through commit. On
failed preparation clear all candidates including the one that failed.
After full success clear displaced values. Read before only when the
slot's changed serial equals the requested presentation and before has
a live token. Reuse an idle declaration for the next presentation of
that key. The linear fallback serves small tables or a stale hint.

## Setup and tick

Import shared/calls.lsrk and GcQueuedArgs from arguments.lsrk.
Keep one GcGameCalls and one Arena[u64] in each simulation root.
The first count words are live. Spare words need no cleanup. Do
not share the writable arena with another game or use it for the
queued argument rows.

| Name | Contract |
|---|---|
| GcGameCalls, gc_calls_new | Start a game at tick zero with a configured row limit. Closed tags are 0 Scene, 1 Field, 2 Ordinary and 3 Example. |
| gc_calls_setup | Takes the setup argument at tick zero. Creates the Field values, Ordinary byte values or Example total. Idempotent refusal once ready. |
| gc_calls_tick | Takes admitted, unpaused arguments. Requires count within the row arena. Advance logical time only on success. |

Both calls return 1 on success, 2 on arithmetic failure, 3 on
invalid arguments or lifecycle and 4 on exhaustion. Discard or
poison a root on 2. Earlier row edits can already be visible. A
failed reservation leaves only spare storage. Scene accepts unit
encoded as zero, Field and Ordinary take unsigned 32-bit counts and
Example takes a boolean word. Ordinary uses one u64 per logical byte.
These tags cover the named game implementations only. A new game
needs its own body and checked registration.

## Game registration and argument shape

For the standalone module place registration.lsrk and the generated
data_shape.lsrk side by side. From the consumer's build directory run
`python3 "$GC_ROOT/oracle/base/shape.py" "$GC_ROOT"` with GC_ROOT
set to this game/core directory. The script concatenates the K
providers already used by the production flat join. It uses no Rust.

| Name | Contract |
|---|---|
| GcGameRegistration, gc_game_register_new | Begin with the setup provider game tag, 60 Hz, 512 rows per page and no bound lists. |
| GcRegisteredList | A stable list ID and three member counts. Resolve the ID against that game's compiled list definitions. |
| gc_game_register_bind | Bind once, core list first. Pass the original qualified list module name as bytes for games with a second list. Failure leaves count zero and any reserved capacity available for retry. |
| gc_game_register_list | Copy one list inside the published prefix. An out-of-bounds read leaves the output unchanged. |
| gc_game_register_shape | Write the game argument shape through the Game Data encoder. Returns its byte count or 4294967295 on unknown game or insufficient output. |

Use an independent Arena[GcRegisteredList] per registry and maintain
count within its length. The four shapes are unit, u32, the one-field
content-test.Args struct and bool in game tag order. List summaries
do not carry the typed column values or resolve arbitrary user code.

## Derived column callbacks

Use shared/rebuild.lsrk once per registered column, in schema order.
Keep the source pass immutable, including the frame arena owned by
Tree. Only lend frame indices from that same pass. Caller holds the
scratch epoch and publishes the final posed revision after success.

| Name | Contract |
|---|---|
| GcRebuildSource | One entity, presence of Transform, parent link, computed pose and matrix, and the frame index. Supply each entity at most once. |
| GcRebuildCell | Destination entity and value. The value is zero for Cache or membership, a frame index for a pose or matrix. |
| GcRebuildColumn, gc_rebuild_new | Per-column body, active count and row limit. 0 saved, 1 empty, 2 zero cache, 3 membership, 4 pose, 5 matrix. |
| gc_rebuild_run | Execute the body over n source rows. Requires n within the source and count within the destination. 1 committed, 3 invalid tag, 4 allocation refused. |
| gc_rebuild_get | Read one cell in the live prefix. A miss leaves the result unchanged. |

Zero preserves a saved column. The derived bodies clear first. After
an allocation refusal the selected column is empty, including when
the spare arena contains partially written cells. Retain the source
and retry or discard the enclosing transaction. A frame index cannot
outlive the computed pose data it names.

## Presentation and view

Use shared/presentation.lsrk with calls.lsrk and arguments.lsrk.
The Field game spawns a dense prefix that never changes length.
Keep the Seen arena private to that one Field instance. Each
corresponding row has the same entity index for the entire game.

| Name | Contract |
|---|---|
| GcFieldSeen | Current value, previous value on a change and a change flag. The flag distinguishes a previous zero from no previous value. |
| GcFieldFrame, gc_field_empty | Live row count and counts of additions, changes and reads of retained rows during the last presentation. |
| gc_calls_present | Present the active game. Requires counts inside their arenas. Status 1 success, 3 wrong game or state, 4 reservation failed. A failed reservation can only extend spare storage. |
| GcResizeView, gc_resize_empty | Retained numeric overlay for instance zero and orthographic height for an identity camera. |
| gc_calls_view | Run a view callback. Tag 4 is the Scene in view_resize.rs. Missing edge anchor or wrong edge or safe area returns 2 before publication. Unknown tag returns 3. Other successful callbacks return 1. |

Tag 4 only selects the presentation and view callbacks. Do not pass
it to setup, tick or registration. The four games in shared/calls.lsrk
have empty view bodies. Only Field declares looks. Distinct slots for
unrelated games, dynamic entities and arbitrary rigs need separate
owners.

## Pending event directories

Use shared/pending.lsrk with an independent GcPendingRows and
Arena[GcPendingRow] for each queue, held list and detached copy.
Events owns the immutable payload batch. Keep it alive for all
copies of a directory. Restrict changes to one writer per root.

| Name | Contract |
|---|---|
| GcPendingRow | Tick, player, InputKind wire tag, pointer view and contact slot, nonzero payload token from the same immutable batch. Tag 3 is primary, 7 slotted, 4 Arguments. |
| GcPendingRows, gc_pending_new | An active count and row limit. Maintain count within the physical arena length. |
| gc_pending_at | Copy one active row. A miss does not change the result. |
| gc_pending_edit, gc_pending_remove, gc_pending_clear | Insert, replace, erase and reset held rows. Retain the spare suffix for later edits. |
| gc_pending_copy | Copy or take the live prefix into a distinct idle destination. A failed reservation cannot consume the source. |
| gc_pending_push | Insert into a sorted pending queue behind existing equal ticks. Return the earlier argument count or 4294967295 on refusal. Only after insertion consume held moves at that tick for the same player, view and slot. |
| gc_pending_argument | Replace an Arguments token by its rank within queued arguments. The caller first validates and stores the new bytes in the Events batch. |

Do not use the low-level held-list edits to reorder the admitted queue.
Compact or release a batch only when no live directory still uses it.
These operations manage the directory. Events still owns decoding,
press and contact validation, tick admission, hashing and save framing.

## Scalar argument codecs

Import shared/argwire.lsrk and the data_codec.lsrk sibling generated
by oracle/base/wire_provider.py. The sibling exposes Game Data's
GDReader. It uses the layout compiled once in the joined core.

| Name | Contract |
|---|---|
| gc_wire_decode | Given a registered tag from 0 through 5, return GDReader with code zero and the word in ty on success. Reject missing bytes, invalid bools and trailing bytes. |
| gc_wire_reason | Write the Game Data diagnostic into caller storage. Returns zero on success or the message length for an argument error. Reserve 64 bytes. |
| gc_wire_encode | Write at the given offset. Return the next offset or 4294967295 on invalid tag, invalid word or insufficient space. Floats use Game Data canonicalization. |

Tags 0 through 5 denote unit, bool, u32, u64, f32 and f64 in that
order. Select the tag from registration. Never take it from a message.
Aggregate types need a separate schema and traversal.

## Typed look access

Use shared/typed.lsrk with look_buffer.lsrk and boxes.lsrk. The
registry must map every distinct concrete game type to a distinct
look ID. Keep both active claims live for the duration of a read.

| Name | Contract |
|---|---|
| GcTypedLook | Contains status, value, has_before and before. Only status 1 carries a value. A zero value is valid. |
| gc_look_downcast | Return 0 for a different requested type, 1 for a match, 2 for an empty or invalid committed claim. |
| gc_look_typed | Read current and the visible prior box. An absent or differently typed prior value clears has_before. |
| gc_look_typed_reason | Emit the empty committed value message for 2. Returns zero for no message or 4294967295 on a short buffer. |

## Instance keys

Import shared/instance.lsrk and payload.lsrk. Use a dedicated
GcPayloadPool, cell arena and byte arena for a namespace of instances.
Never change bytes after interning or create a claim by copying a
record without retaining. Keep an instance's claims alive while any
declaration, table or observation still uses its token.

| Name | Contract |
|---|---|
| GcInstanceKey, gc_instance_empty | A vacant claim scoped by namespace and index in that order. The world index is u32::MAX. |
| gc_instance_intern | Intern canonical Key::write bytes. A match retains the existing claim. Failure leaves the empty destination unchanged. |
| gc_instance_token | Obtain an owner ID for the instance table. Zero means absent or stale. Use a separate table for entity owners. |
| gc_instance_order | Compare scopes and canonical bytes. Returns 1 less, 2 equal, 3 greater or 0 for an invalid operand. |
| gc_instance_drop | Release one claim. The last release may compact bytes. Resolve again before lending a key span. |

Use gc_payload_share to clone a live claim in the same scope.
Pool-local tokens denote identity only. Ordering always uses the
scope and bytes and a byte prefix sorts first.

## Registered capabilities

Use shared/capability.lsrk and a dedicated Arena[GcCapability] per
world. The body ids are 1 for Counter("a"), 2 for Counter("b"),
3 for Dropper, 4 for Probe, 5 for Double and 6 for Tally. Preserve registration
order in this arena. Keep separate sorted indices for saving.

| Name | Contract |
|---|---|
| GcCapability, gc_capability_make | Construct the registered body. Return the new slot. Unsupported bodies, duplicate names and allocation failure return 4294967295. |
| gc_capability_type, gc_capability_find | Get the game type or zero for an unknown body. Both Counter bodies have type 1. Find returns the first matching slot or 4294967295. |
| gc_capability_write | Set the word of an existing Counter, Double or Tally. |
| gc_capability_cost, GcCapabilityState, gc_capability_checkpoint | For a registered body, capture the value word for the eight-byte checkpoints and no payload for zero-cost checkpoints. |
| gc_capability_restore | Use a snapshot from the same registration slot. Return 1 on success, 0 on mismatch or 2 on Tally interruption before its write. |

The closed bodies use no EngineKey. Keep the Probe tick log with
the game owner outside the checkpoint. A caller that can register
other implementations must bind their effects separately.

## Built-in track interpolation

The [Math implementation](shared/lerp.lsrk) is vendored unchanged.
Use one copy of its [public interface](../math/EXPORTS.md). GMV2, GMV3,
GMQuat and GMPose are Math records. The entry points are gm_lerp,
gm_channel, gm_colour, gm_v2_lerp, gm_v3_lerp, gm_q_lerp,
gm_pose_lerp, gm_array_f32, gm_array_u8, gm_array_q and gm_array_pose.
Input phase is already eased. A writable array holds the starting value.
Keep its storage disjoint from the target.

## Page access

[Store](../store/EXPORTS.md) owns both providers. Copy the file you
need once per module graph.

- [loan.lsrk](shared/loan.lsrk) exports GsRowLoan, gs_loan_contains,
  gs_loan_open, gs_loan_find, gs_loan_write and gs_loan_publish. Hold
  the page across the loan. Confirm a contiguous range before use.
- [slot.lsrk](shared/slot.lsrk) exports GsByteSlot, gs_slot_claim,
  gs_slot_find, gs_slot_write, gs_slot_read, gs_slot_erase and
  gs_slot_address. One byte arena owns initialized rows. Keep offsets
  through growth and discard all descriptors before arena release.

## Look deadlines

Import shared/until.lsrk with boxes.lsrk and look_buffer.lsrk. Keep
each immutable track prefix alive with its box and keep mutable rule
state with the callback registration.

| Name | Contract |
|---|---|
| GcUntilRule, gc_until_new | Body 0 is still, 1 takes the latest track end, 2 implements the countdown in the Fragile callback. Zero remaining disables the failure. |
| GcLookTrack | Start tick, duration in ticks and 16-bit phase. A nonzero phase rounds the deadline up one tick. |
| GcUntil, gc_look_until | Read the live box and the first n tracks. Status 0 means no deadline, 1 carries a tick, 2 indicates callback failure, 3 signals an invalid registration or claim. |

An empty box does not dispatch. An overflowing end suppresses the
whole deadline. Zero is a valid returned tick when status is 1.

## Renderer client

[The published declarations](oracle/renderer.tsv) record the four
interfaces and the dependent public record layouts. The build compares
them with the original field order, types, argument labels and edit
modes. Give incompatible layouts a new name. Additional operations
can live alongside the published ones.

[render_test.lsrk](shared/render_test.lsrk) imports all four interfaces
together. Vendor the nine siblings named by its import lines. The first
attempt fails after reading a view change. The second uses a fresh
ticket on the sealed image, checks the direct and searched values,
clones the owner and commits both cursors. Jobs can keep that owner
past the read. The camera loan lasts until the view's next update
or clear, independently of the read ticket.

## Owner for game/render-core

Vendor [owner.lsrk](shared/owner.lsrk), [instance.lsrk](shared/instance.lsrk)
and [payload.lsrk](shared/payload.lsrk) together. See
[owner_test.lsrk](shared/owner_test.lsrk) for the transitive record imports.
Keep one dedicated immutable instance pool and arena pair across jobs.
Serialize changes to its claims. Retain the pair until all jobs release
their owners.

| Name | Contract |
|---|---|
| `GcRenderOwner` | `tag: u32, key: GcInstanceKey`. Tags 0 empty, 1 entity, 2 instance. |
| `GcOwnerKey` | `view: bool, id: u32, tag: u32, scope: u64, token: u64`. View false normalizes id to zero. Tag zero means expired. |
| `gc_owner_empty`, `gc_owner_entity(index, generation)` | An empty destination or an owned entity value. All u32 pairs are valid. Store checks entity membership separately. |
| `gc_owner_instance` | Intern the namespace, entity index and canonical key bytes into an empty destination. Failure preserves the destination. |
| `gc_owner_clone`, `gc_owner_release` | Take a claim into an empty destination, or drop one and empty the source. Never release a borrowed copy. |
| `gc_owner_live`, `gc_owner_key` | Check ownership and obtain the scoped lookup key. Keep a claim while using the key. For entity, scope packs index above generation. For instance, scope packs namespace above index and token identifies the interned bytes. |
| `gc_owner_equal`, `gc_owner_order` | Compare live values within this pool. Order codes 1, 2 and 3 mean less, equal and greater. Stale or empty operands return false and 0. |

Use the key for lookup. Sort by optional view, then gc_owner_order, then
part. Tokens survive compaction but their numeric order has no meaning.

## Sim read transaction for game/render-core

Vendor [simread.lsrk](shared/simread.lsrk). This module has no imports.
[simread_test.lsrk](shared/simread_test.lsrk) exercises a four-frame
reader and a failed producer before each successful commit.

| Public record | Role and fixed representation |
|---|---|
| `GcRenderClock` | Five u64 fields lifetime, revision, tick, world serial and reset, then generation (u64), view (u32), overlay serial and cleared serial (u64), presented (bool). Generation zero means no attached view. |
| `GcRenderRead` | Unique identity and ticket (u64), active and ready flags, width and page count (u32), current and committed clocks. |
| `GcSimLoan` | Identity and ticket (u64). Zero ticket is refused. |
| `GcRenderPage` | Page number (u32), floor revision (u64), first arena offset (u32). |
| `GcPoseSample` | Last mark (u64), presence flag, then ten u32 pose bits in translation xyz, rotation xyzw and scale xyz order. |
| `GcPoseRange` | Status, physical page number, first and exclusive end (u32), whole flag. |

1. Keep one gc_simread_new(nonzero identity) per live producer stream.
   Pair it with dedicated GcRenderPage and GcPoseSample arenas. Allocate
   a fresh identity on replacement. Never use an old copy of the root.
2. Start from gc_simread_empty and fill the clock from the publication.
   Call gc_simread_stage for pages of 64 or 512 rows, then gc_simread_append
   in increasing page number order. Use gc_simread_put with the appended
   page's zero-based ordinal. Keep removals with their mark. Merge marks
   and floors by maximum across primary and fallback, preferring the
   primary pose. A failed stage or fill requires restaging before begin.
3. gc_simread_begin seals a presented image. Pass the loan to jobs and
   the same live root to gc_simread_live, gc_simread_clock and
   gc_simread_prior. The prior clock is empty on a lifetime change.
   gc_simread_cursor returns 0 for expired or unavailable, 1 for the
   retained delta window and 2 for a full read. World and overlay have
   independent cursors. Use the committed clock's serial or overlay.
4. gc_simread_page takes a page ordinal and two eight-word outputs
   for changed and present bits. Status 0 refuses, 1 means unchanged,
   2 supplies a span. gc_simread_range returns 1 for one absence or 2
   for a contiguous present run in the requested interval.
   gc_simread_pose copies ten exact words for one present index.
5. Call gc_simread_finish once after all jobs join. Success advances
   both cursors. Failure expires the ticket and leaves committed state
   untouched. Retry with begin on the same sealed image or restage.
   The owner must mediate every arena edit and serialize transitions.

## Camera for game/render-core

Vendor [camera.lsrk](shared/camera.lsrk) alone. Use gc_camera_identity
to initialize an output and gc_camera_make to construct a validated
GcCameraFrame. Its ten pose words are translation xyz, rotation xyzw
and scale xyz. They are followed by perspective (bool) and the four u32
fields size, near, shift_x and shift_y. Supply original f32 bits. Size
is height or vertical field of view. Orthographic near is normalized to
zero. gc_camera_reason and the constructor return 0 for success, 1 for
height, 2 for field of view, 3 for near, 4 and 5 for horizontal and
vertical shift. A wrong pose length returns 6. Failure preserves output.

GcRigHistory stores view (u32), lifetime, generation, sequence and tick
(u64), showing, moving and previous (bool), current and before frames.
Call gc_camera_history with a unique nonzero view lifetime and the
presentation generation. Use a fresh lifetime when replacing a history.
gc_camera_update publishes a shot, preserving the previous tick across
same-tick reframing. A cut forgets the predecessor. gc_camera_clear
clears motion, camera and predecessor on removal. Each successful edit
invalidates outstanding GcCameraLoan values. The loan holds view,
lifetime, generation and sequence in the same order and widths.

Use gc_camera_borrow, gc_camera_live and gc_camera_read against the
authoritative history. A before read returns false on equal images,
using f32 equality. Reads always retain the original bits. The shot
source remains the game's rig or explicit camera. The publication
history and its lifetime belong to K.

## Boundary hook

Use shared/boundary.lsrk with capability.lsrk. The World owner
freezes the store and dispatches registered hooks in order.

| Name | Contract |
|---|---|
| GcProbeState, gc_probe_new | A dedicated log cursor, write flag and panic flag. Keep the active prefix of the tick arena alive with this probe. |
| gc_boundary_call | Call Probe at a frozen boundary. Record the observed tick before checking the flags. Return 0 on success, 1 for a refused write, 2 for a callback panic, 3 on invalid dispatch and 4 for allocation failure. |
| gc_boundary_retire | Retire one Dropper once during world destruction. Never run this while propagating a failed hook. |

Only the registered Probe hook has a body here. A missing hook in
the registration is skipped by World.

## Detached presentation proof

Import shared/proof.lsrk and look_buffer.lsrk. The detached run has
its own row, scope and break arenas. Keep these captured prefixes
immutable until release. Clone the log, sorted index and free index
with the existing Looks operations. The two stores may use separate
physical layouts only after the proof clone has been checked.

| Name | Contract |
|---|---|
| GcProofSnapshot, gc_proof_empty | Idle root. Settings value 32 represents None, outside the five settings bits. Faults start at zero. |
| gc_proof_snapshot | Capture full ten-word physical slots, four-word dependencies and pending break pairs before presenting. Retain the immutable current and previous tokens in each live slot. Failure unwinds acquired claims and leaves the root idle. |
| gc_proof_retire | Release precisely the saved claims and reset a live root. Only retire after the last detached reader has finished. |

These functions require the Looks layout and a single immutable look
pool. Snapshot the physical rows through the slot count, including
holes. Never pass inline values in the two token fields. A previous
token at offset 8 is owned when the word at offset 9 is nonzero.
A zero birth at offset 4 means both tokens in that slot are dead.

## LookChange and Looks row for game/render-core

Vendor [change.lsrk](shared/change.lsrk) with simread.lsrk, owner.lsrk,
instance.lsrk, payload.lsrk, look_buffer.lsrk, boxes.lsrk and typed.lsrk.
See [change_test.lsrk](shared/change_test.lsrk) for the import list.

| Record | Fixed fields |
|---|---|
| `GcRenderLookRow` | GcRenderOwner, born and changed serials (u64), current and previous GcLookBox. Zero birth marks a hole. |
| `GcLookNotice` | Borrowed GcRenderOwner, look ID (u64), kind (u32). Kinds 1, 2 and 3 are Added, Changed and Removed. |
| `GcChangeEntry` | Notice, physical slot (u32), original birth (u64). Private to the publisher. |
| `GcChangeBatch` | GcSimLoan, view flag, serial (u64), whole flag, restart tag (u32), tick (u64), count (u32), sealed flag. |
| `GcChangeLoan` | GcSimLoan, view flag and event ordinal (u32). Pass to jobs by value. |

Keep a separate publication arena for each stream and scope. Pin owners
and boxes, including owners of removed rows, until all readers finish.
Open one batch per ticket and scope with gc_change_begin. Pass the
producer's restart tag (0 none, 1 restore and tick, 2 another history).
Tag 3 refuses the batch. A full read takes the current rows in key
order as Added. Otherwise push the events since the committed cursor
in publication order. gc_change_push takes the recorded row, slot and
kind. gc_change_seal ends staging. Readers never edit the slots or log.

gc_change_at identifies an event. gc_change_notice returns a zero kind
for a refused loan. gc_change_value checks owner, slot, birth and look
without searching. gc_change_search is the independent Looks::row
control by owner and type. Both return GcTypedLook with status 0 absent,
1 present, 2 invalid box, 3 expired or unsealed. The predecessor is
visible only for the current serial. Use a lossless closed payload or a
retained game-specific typed handle as the value word. The caller must
keep its actual typed storage alive. Finishing the Sim loan expires all
events, including events of a failed attempt.

## Store dependencies available to Core consumers

The original contracts and field layouts are published in
[Store's exports](../store/EXPORTS.md). Core vendors these unchanged.
The following files are siblings under shared/. The implementation
and corresponding import driver are compared byte for byte with Store
by oracle/providers.py during every joined build.

| Interface | Vendor files |
|---|---|
| PreparedMap | banks.lsrk |
| Capture and Column | versions.lsrk |
| Staged and Kind | detached.lsrk, versions.lsrk, kind.lsrk |
| Fetch, Query and Holds | fetch.lsrk, versions.lsrk |
| Marks and ChangedPages | effective.lsrk |
| Work and PresentWork | meter.lsrk |

## Game Data dependencies available to Core consumers

Copy the sibling files listed below from shared/. [Game Data's
exports](../data/EXPORTS.md) specify the field layouts, operation
names, refusal codes and capacity retry rules. Core checks these
sources and their three import tests against that publication.

| Interface | Vendor files |
|---|---|
| Shape, About and Wire | records.lsrk, shapes.lsrk |
| Data encode and decode | records.lsrk, shapes.lsrk, values.lsrk |
| Fragment and DecodeError | records.lsrk, diagnostics.lsrk |

Keep GdsGraph with its initialized words and bytes. A shape handle
indexes that graph. A GdsFragment retains offsets into GdsNotes.
Retain the notes bytes as long as any such offset is reachable.

## Registered capability save and load

Vendor [capwire.lsrk](shared/capwire.lsrk),
[capability.lsrk](shared/capability.lsrk) and the existing
[data_codec.lsrk provider](oracle/base/wire_provider.py).
The [driver](shared/capwire_test.lsrk) covers the six registered
bodies in the capability pool. The registration slot selects the body.

* gc_capability_save writes at the supplied u32 offset, returning the
  end offset or u32::MAX on refusal. Omit an empty result from both
  digest and save. Sort names separately from the registration slots.
* gc_capability_load takes one bounded section, empty for an unnamed
  capability. GcCapabilityLoad has three u32 fields status, pos and
  at. Status 0 commits the callback, 1 signals End, 2 signals trailing
  bytes and 3 refuses an unknown slot or unregistered body. pos is
  the reader position. at is the DecodeError position.
* Load into a detached World in registration order. A successful read
  writes the slot before checking the end of the section. Discard
  the detached World on any failure. A new game-specific body needs its
  own dispatch branch and contract.

## Column registration

Import [columnkind.lsrk](shared/columnkind.lsrk) alongside Store's
[kind.lsrk](shared/kind.lsrk) and [page_layout.lsrk](shared/page_layout.lsrk).
The game supplies a GcColumnSpec per concrete declaration. Use the
type's stride and alignment, its drop requirement, the registered ID
and a handle to its immutable shape. The four body codes select saved
Copy, saved Clone, derived Copy and derived Clone in that order, starting
at one. A derived column has shape u32::MAX. Clone can have no drop glue.

Call gc_column_kind with 64 or 512 rows and the target allocation ceiling.
The result holds the shape and the Store registration, including the
presence header, alignment, offset and size. Refusal preserves the
previous result. gc_column_kinds fills a private directory in declaration
order. A successful count selects its active prefix. Discard the build
on u32::MAX, including any earlier writes. Keep the old directory live
until all lists have succeeded. Neither operation constructs game values.

## Parsed save directory

Generate save_parser.lsrk in the consumer's scratch directory with
`python3 "$core/oracle/base/save_provider.py" "$core"`. The provider
exports GcSavesParsed and GcBlockResult using the original layouts.
Copy [parsed.lsrk](shared/parsed.lsrk) alongside it. The production
join uses the same Core decompressor and Saves parser once.

- gc_parsed_read returns the parser header and builds a typed directory
  in declaration order. On success retain the original bytes with the
  prefix of columns + resources + caps entries. Keep the directory
  private during construction. Discard its writes on any nonzero code.
  Code 12 requests more triples, 13 requests more shape scratch and 14
  requests room for the entry count in detail.
- GcParsedEntry holds the ID, storage, digest, header offset and width,
  body offset and encoded size. Storage 0 is packed, 1 content, 2 compact
  and 3 a capability. A content digest occupies the digest field and has
  no shape. For the other rows header and width locate the shape wire
  or UTF-8 capability name. Offsets exclude length prefixes.
- gc_parsed_find returns the first matching index in the requested
  column or resource range. MAX denotes a miss or unusable range.
- gc_parsed_section takes the row and its raw body loan. Status 1
  keeps the input borrow. Status 0 uses the decoded prefix of the
  caller's independent destination. Status 2 rejects a bad loan or
  block. Status 3 requests more room. Do not reuse the destination
  while the decoded value is live.

The initial parse takes a single K byte slice. Use a separate loan
for each expanded section. The 64-bit segmented input cursor remains
an open interface for larger saves.

## Projection callbacks

Run `python3 "$core/oracle/base/projection_provider.py" "$core"` in
scratch. Place [projection.lsrk](shared/projection.lsrk) alongside
projection_ops.lsrk. The directory decision is Looks' original
gc_looks_directory_project. Its result has the same fields.

GcProjection specializes Projected.state to publication Rows. Use
one fresh arena of GcProjectionCell per directory. The cells contain
parallel columns for the name index, live vector, pending operations
and serial log. Use the prefix selected by each count. Intern equal
static names together in [0, names) before constructing the directory.
A value token identifies the whole immutable Publish, including bytes,
shape and refusal. Pin that table for the lifetime of every referencing
directory and log. The caller owns retirement of those table entries.

1. gc_projection_new attaches the publication look. Call
   gc_projection_begin with Looks' advanced serial to expire the log.
   gc_projection_prepare clears pending descriptors.
2. gc_projection_record ignores a different look. A removal retains
   the old name. Pass u32::MAX for a set and retain its u64 slot.
3. gc_projection_copy copies the complete private directory, including
   pending descriptors. gc_projection_reserve prepares enough room for
   all pending writes. Discard a failed candidate.
4. For each cursor, call gc_projection_publish with the committed slot
   and value for a set. A removal reads its captured name. Publish
   the candidate only after all edits succeed. gc_projection_find
   returns the live index or u32::MAX. An update preserves the birth,
   a removal moves the last row and a later set starts a new birth.

## Sealed resource slots

Generate seal_hash.lsrk in scratch with
`python3 "$core/oracle/base/seal_provider.py" "$core"`.
Place [seal.lsrk](shared/seal.lsrk) and [payload.lsrk](shared/payload.lsrk)
alongside it. The generator selects Content's canonical hash body.
The complete join uses the original definition.

Create a GcSealedSlot with gc_seal_empty and the schema lifetime,
registration slot and resource ID. Each nonempty slot owns a claim
in that schema's GcPayload pool. gc_seal_blob accepts the canonical
Blob byte-vector wire after resolution. gc_seal_read returns a typed
read loan that excludes the count. Keep the pool fixed during that
read. Resolve the handle again after any release that compacts storage.

gc_seal_capture retains a new claim and digest for a ResourceCapture
or pending edit. gc_seal_set installs resolved content and marks its
revision even for the same root. gc_seal_restore leaves the mark alone
on identical roots (1) and returns the displaced value in held on
replacement (2). Zero rejects the restore. Restore all slots before
running gc_seal_release on held. Release each retired capture and
queue claim once.

## Resource decode and independent clone

Import [resourcewire.lsrk](shared/resourcewire.lsrk) with
[payload.lsrk](shared/payload.lsrk) and data_codec.lsrk generated by
oracle/base/wire_provider.py. The registration supplies both the ID
and the immutable body choice to gc_resource_empty. Body 1 is the
data test's Table with a Vec of raw f32 bits. Body 2 is the supplied
Blob byte vector and 3 is Seen's single byte.

gc_resource_decode starts at the caller's reader position and leaves
any suffix for the enclosing reader. A result has code, at, why and
pos. Code 0 publishes the root, 1 means end, 2 rejects a count, 8
requires storage and 9 rejects the destination or registration.
Only publish the detached slot after the enclosing reader finishes.

gc_resource_clone_rc takes an exact-width scratch loan and creates a
distinct root. gc_resource_encode emits the exact-width body without
a presence byte. It canonicalizes NaNs without modifying the stored
bits. Keep the two claims separate even for equal data. Retire each
with gc_resource_dispose. Checkpoint sharing continues to use
gc_payload_share until the slot needs a writing clone.

## Migration load hook

Generate load_routes.lsrk with oracle/base/loadhook_provider.py and
the Core directory argument. Import shared/loadhook.lsrk with it.
GcLoadHook records the installed definition, build identity, direct
and chain refusal flags and fault setting. Lend the same flattened
source identity pairs that registration checked. The one-based path
in GcLoadStep selects the associated ordered steps.

gc_load_check returns the direct registration error before a chain
error. gc_load_accepts handles identity equality and an installed
continuation. gc_load_select takes the original save and the load
mode. Use 0 for ordinary loads, 1 for field reports and 2 for counted
work. Stage 0 refuses, 1 invokes the selected preparation and 2 uses
the original save. A listed path with zero steps still continues.
Call gc_load_prepared once after stage 1. Stage 3 selects the complete
migrated loan. Keep the original loan through refusal or installation.

## Declared fields and stable order

Core takes [fields.lsrk](shared/fields.lsrk) and
[sort.lsrk](shared/sort.lsrk) directly from Game Data. Use them with
the current [records.lsrk](shared/records.lsrk). Fields also imports
[shapes.lsrk](shared/shapes.lsrk). The joined build includes each once.

gds_field_count and gds_field enumerate a declared record in wire
order. Name locations are byte offsets in the graph. Use
gds_fields_match for a checked list of field names. A saved shape
alone cannot supply a name. Offset and width are u32 maximum where
they depend on the encoded value.

For a packed key use gds_sort_by_key. For a typed comparison keep
GdsOrder between gds_order_begin and gds_order_step. Each request
compares original indices. The result maps old indices to destinations.
Keep keys and compared items unchanged until the permutation is ready.

## Registered resource shapes and About

Use [resourceinfo.lsrk](shared/resourceinfo.lsrk) with records.lsrk
and shapes.lsrk. Use the same registration as resourcewire.lsrk.
The body numbers are 1 for Table, 2 for Blob and 3 for Seen.
gc_resource_shape checks the registered name hash and appends one
independent declared shape to the caller's GdsGraph. Status 8 asks
for more storage and 9 refuses an unknown or mismatched registration.
Use the returned shape handle with gds_shape_read and gds_field.

Call gc_resource_about for tools only, with the same checked body.
Index 1 of the returned description identifies its field and 2 its
plain item. A root kind of 0 rejects a missing declaration. The Rust
short name starts at root.name relative to the shape's types stream
and occupies short_len bytes. The field has no default and an empty
unit. Table is named and the others use positional fields. All three
have a single field tagged zero. Preserve the full declared name
separately from the Rust short name. Only the shape wire bytes go
into the save header.

## Recording presentation dependencies

Generate read_ops.lsrk in scratch with
`python3 "$core/oracle/base/recording_provider.py" "$core"`.
It makes Reads' GcReadRecorder, GcReadState and GcEntity visible
alongside [recording.lsrk](shared/recording.lsrk). The root join
uses the original definitions. The generated GcEntity comes directly
from types.lsrk. Import it from read_ops in this client.

Start gc_read_begin once for a frame. Keep the outside triples across
scope changes. Use gc_read_enter with the complete owner identity,
including generation. Keep the first 64 component bits inline.
Lend a u64 spill buffer and separate active and outside triples.
gc_recording_step accepts a single operation step from the
[Reads table](reads/NOTES.md). Its status is 0 for success, 1 for
short spill, 2 for short active, 3 for short outside, 4 for abort
and 5 for invalid input. Grow only the indicated buffer, preserve
the live prefix and retry that step. The changed_subtrees steps
are numbered 0 through 3. Use a zero fault mask in delivery.

Call gc_read_leave even on unwind. An aborted recording is discarded.
Before the next enter, pin a successful scope and walk its bank with
gc_recording_start and gc_recording_next. Supply the owner's index.
Status 1 yields tag, a and b. Status 0 ends the iteration. Status 2
rejects an invalid position or a short loan. Pass each row to
gc_frames_record together with the scope key in the detached frame.
Walk the outside bank once after the last scope. Keep the source
loans stable until iteration ends.

## LookRows for one-word records

Import shared/held.lsrk and stage data_shape.lsrk with
`python3 "$core/oracle/base/shape.py" "$core"` in the sibling directory.
GcHeldDirectory borrows two session arenas, GcHeldRow for the ordered
index and u8 for the key spellings. Start with gc_held_empty, then use
gc_held_set on a detached directory. It validates UTF-8, hashes the key
and checks its spelling before replacement. The registered concrete
type token is separate from the authored row ID. For Style the u32
value also determines all four bytes of the canonical encoding.

The session lends the completed directory and retains the old root
through the last reader. In increasing (row, key) order, call
gc_held_changed on each new item against the old directory with
removal=false, then on each old item against the new directory with
removal=true. For the first loan use the sorted baked records as the
old directory. The caller supplies the declaration check to gc_held_get.
Its u64 maximum sentinel denotes a failed read. Only debug lookups
increment the binary search probe counter. Read slots remain fixed
for each loan. Other encoded shapes still require a matching codec.

## Computed and supplied Blob initializers

Stage data_shape.lsrk, seal_hash.lsrk and maker_ops.lsrk via
oracle/base/{shape,seal_provider,maker_provider}.py, passing the
Core directory to each generator. Import shared/maker.lsrk with
arguments, payload, seal and the generated siblings. GcBlobMaker
is the immutable schema registration for the repeated-byte maker or
the supplied Blob resolver. GcMakerInput carries the argument type
and the source lookup for this invocation. gc_maker_check verifies
the plan against its slot and applies Content's refusal order.

gc_make_blob reads setup arguments for computed values. Supplied
values go through the selected resolver with canonical re-encoding
and digest comparison. Both branches use a detached empty GcSealedSlot.
Only success publishes work and assigns a claim. Use gc_seal_release
on abandoned candidates. The session lends scratch and owns the pool.
Status 8 denotes insufficient space or an invalid destination or
resolver. Content refusals keep the E0490 through E0497 numbers.
The source budget, batch transaction and pending edits stay with
the enclosing Content session.

## Input anchors

Use shared/anchors.lsrk and the Events row definitions. For an
import build run oracle/base/shape.py and oracle/base/anchors_provider.py
with the Core directory as their argument in the sibling directory.
The aggregate uses Events directly. Standalone groups that include
the Events manifest can request joined(events=True).

GcAnchorStore describes two live prefixes of simulation-owned arenas
of GcEventsAnchorRow and GcEventsHeldRow. Create it with gc_anchors_empty.
Use gc_anchors_primary for primary edits and gc_anchors_index for the
press position. Use gc_anchors_admit for logical slots, then gc_anchors_slot
to look up the original down. A lookup returns the corresponding live
count on a miss. Admission returns 1 for a visible event, 0 to suppress,
5 for a disabled or invalid slot, 6 for an invalid phase or ray flag,
and 9 for failed growth. The caller retains the old root until the new
tick commits. gc_anchors_write emits the save extension, returning the
byte count or u32 maximum for insufficient space. Discard partial bytes
on failure. Events' decoder validates saved slots before restoration.

## Held actions, axes and tick edges

Import shared/actions.lsrk with instance, payload and the generated
data_shape sibling. Register each (player, UTF-8 name) with
gc_actions_register in a dedicated name pool. It returns a borrowed
key. The directory owns one immutable claim. Keys survive sorted
insertions. Re-resolve an index with gc_actions_find after edits.
The simulation retains this directory and the edge arena while its
input root is live. gc_actions_drop releases the claims after the
last read. Empty names are valid.

Call gc_actions_begin on a detached tick candidate. Present the
Events streams in their admitted order to gc_actions_apply with
tags 0 for press, 1 for release and 2 for axis. Axis components are
raw f32 bit patterns. A folded interval requires gc_actions_fold
before publication. It retains the final state of each stream and
produces releases in player and name order. Filter the edge prefix
on its press bit for the two ordered tick views. The caller validates
the 60-tick public read window and the upstream queue limits.
gc_actions_consume suppresses a buffered press immediately and
gc_actions_finish commits that consumption. Pointer and message
queues remain separate. This interface retains registered names
until the input root is retired.

## Detached messages and cues

Import shared/mail.lsrk beside data_shape.lsrk and the mail_ops.lsrk
projection generated by oracle/base/mail_provider.py. In standalone
joins including Delivery, use joined(delivery=True). A simulation
owns one GcOutboxImage with its GcMessage and GcCue arenas, two byte
arenas and a GcMailReader arena. Use gc_mail_empty with a stable unique
identity for this image owner. Retain all five arenas together through
every clear. Use a fresh identity for another image, including a fork
or a reconstructed owner.

Pass both canonical streams, their row offsets and the digest from the
same verified snapshot to gc_mail_capture. It checks row boundaries,
topic UTF-8 and cue tags. The producer authenticates the snapshot and
supplies the running digest. A failed transfer publishes no rows.
gc_mail_borrow issues a generation and serial for one reader. Check
active before use. gc_mail_cut returns the two counts with tick strictly
below confirmed, stopping at the first unconfirmed row in each stream.
For a full checkpoint, use zero and the published count. For a drain,
read the prefix and suffix separately. gc_mail_read copies whole frames
and writes offsets relative to the selected stream. Use exactly the
requested count and the returned byte length. Discard both output
buffers on u64::MAX. No operation here advances the running digest.

gc_mail_return consumes the loan. A copied handle cannot return the
same slot twice or read a recycled slot. gc_mail_clear refuses any
active reader. The simulation may release the backing after the last
clear. Borrowing and capture refuse exhausted identifiers.

## Pending presentation breaks

Import shared/breaks.lsrk and the break_ops.lsrk sibling from
oracle/base/breaks_provider.py. A standalone join with Frames can use
joined(frames=True). The simulation keeps GcPresentBreaks with a u32
link arena, a GcBreakPair arena and the ordered GcEntity arena. Start
empty and preserve these three arenas together across frames.

Call gc_breaks_push after hierarchy filtering. The first occurrence
of an entity index appends a row. A new generation replaces that row
in place until the next take. On allocation refusal the previous live
prefix is unchanged. gc_breaks_copy returns the count, or u64::MAX
for a short destination. Each word stores index in its low 32 bits and
generation in its high 32 bits. Use take=false for proof and preview.
Take only at the consuming presentation step. Copy to separate storage
retained through the last reader. On rollback clear the count with
the world breaks, keeping the directory for validated reuse.

## Waking deadline readers

Use shared/wake.lsrk with wake_ops generated from Frames by
oracle/base/wake_provider.py. The standalone projection flag is
frames=True. Pass gc_wake_build the recorder's installed wake flag
and the four-word dependency bank from Frames with its live entry
count. For tag 10, Frames has already folded Before deadlines to the
earliest one per scope. The returned GcWakeIndex and GcWakeUser arena
belong to that same bank. Build with the spare and switch them together
on publication. An unready result cannot be published.

gc_wake_due with outside=true returns the bank offset or u32::MAX
if no outside Before crossed. Use this after checking ordinary reads.
For a group, supply outside=false, the group number, the existing target
count and a writable target slice. Select by the last published tick
and the current tick. Check ok before using the new count. A capacity
refusal preserves the supplied prefix and writes no targets. Perform
the normal Frames target sort and deduplication after all selectors.
Retire this directory when its dependency bank can be reclaimed.

## Stored view rigs

Use shared/rigslot.lsrk with camera.lsrk and the rig_ops.lsrk
sibling from oracle/base/rigslot_provider.py. In a standalone join
with Views, pass views=True. One GcRigSlot belongs to the KeptView.
Tags 1, 2 and 3 select Counter, InsetRig<false> and InsetRig<true>
from view.rs. Tag zero is empty. gc_rigslot_install keeps motion on
a same-type visit. Changing a live type requests a cut. Use
gc_rigslot_edit only with the matching concrete type.

gc_rigslot_shot accepts a tick and GcRigKey. Supply the original f32
bits for size, safe rectangle and scale, the revision, a lossless
settings mask and the retained anchor identity. Keep the identity
live through copies. Use the same identity only while referring to
the same anchor revision. A result with ready=false leaves the
displayed camera alone. The pending cut on the slot is separate
from the shot cut. Consume it through Views' publication path.
gc_rigslot_copy requires an empty destination. Release both slots
independently. gc_rigslot_cut forgets a prior step. Releasing a slot
leaves the displayed camera policy with Views.

## Scope declaration lookup

Import shared/runindex.lsrk and its payload, instance and owner
siblings. Retain one GcRunIndex and an ordered GcRunRow arena per
staging run. GcRunLink is scratch for the current declaration pass.
Start with gc_run_empty and call gc_run_prepare with the previous
publication flag. Use false for a fresh or interrupted run. Preserve
the rows and the same owner pool across preparations.

gc_run_declare borrows a GcRenderOwner and the complete u64 look id.
The return value is the slot in first-declaration order. Refuse on
u32::MAX. An instance row acquires its own claim, so the caller may
release its input after the call. A key change resets the row's born
hint to zero. Use it with the matching staged GcDeclaration and
refresh it after resolution. Repeated declarations address the same
value slot. Stage and release the concrete value in the normal
producer path. Only the used prefix belongs to this pass. The run
retains spare rows until reuse or gc_run_drop. Never clear the row
arena before dropping its owner claims.

## Reading a view overlay

Import shared/overlayroot.lsrk and the dependencies listed at its head.
Open gc_overlay_begin on the renderer's GcSimLoan with the restart
reason and tick for this view. The ticket, view id, generation and
overlay serial must stay together. The producer owns its durable
claims. Give this root a separate GcRenderLookRow arena and a
GcChangeEntry arena. gc_overlay_put consumes an owned row in
strict (Owner, look id) order, including a claim for the key and for
each nonempty box. Use gc_owner_clone and gc_buffer_retain when
the producer keeps its original values. Refusal leaves the input
untouched. Token zero is allowed only on the predecessor.

Check root.batch.whole after opening. On a restart gc_overlay_seal
enumerates the retained rows in order. Otherwise use gc_overlay_event
with a separate key claim per event, the original birth and the change
kind in log order before sealing. For an absent key use a stored
nonzero birth from the change. gc_overlay_read performs binary search
and typed projection while the ticket is live. gc_change_at,
gc_change_notice and gc_change_value consume the same batch and
arenas for direct access. Release no claims through these borrowed
copies. Finish or cancel the simulation ticket, then retire the
publication with gc_overlay_retire. This also cleans up an unsealed
staging prefix. Reuse its arenas only after retirement.

## Checkpoint slots

Import shared/roots.lsrk with root_ops.lsrk generated by
oracle/base/roots_provider.py. A standalone join with History
can request joined(history=True). Use a nonzero, never-reused session
id with gc_roots_new. Keep one GcRootSlot arena and History's existing
pin table for that session, including all open children. A GcRootId
with generation zero is a refusal.

gc_roots_hold snapshots a whole GcSim and pins its thirteen fields.
Check gc_roots_live before using a slot for a synchronous borrow.
Use gc_roots_open with a vacant child and the session's lifetime
serial. It issues new history and presentation identities, drops the
recording binding and preserves the captured clock. gc_roots_window
only narrows the log to a suffix. Pass the validated result of Queue's
prefix release. The other checkpoints keep their own ranges.

Start one retirement with gc_roots_drop. The handle expires
immediately. Ask gc_roots_next for a final provider reference,
release the corresponding typed root, then return that same handle
and completion to gc_roots_ack. On a zero generation check
gc_roots_finish. A failed release quarantines the remaining roots.
Never reuse the slot after quarantine. History owns restore and
open policy. Store, Resources and each provider own their pinned
contents.

## Registration and migration plans

Import shared/paths.lsrk and shared/loadhook.lsrk with load_routes.lsrk
and plan_ops.lsrk from oracle/base/loadhook_provider.py and
oracle/base/paths_provider.py. The joined form uses the same
gc_saves_direct and gc_saves_plan as Saves.

Start a GcMigrations with the active identity and the game's registered
Fields record id. Keep a GcMigrationPath arena, a GcMigrationOp arena and
a writable slice of saved (logic, content) pairs together. Use
gc_paths_add in declaration order. Use gc_paths_commit even for a
direct path with no steps. On capacity failure retry the same operation.
A committed invalid continuation retains its first error and listed
identities. Check gc_load_check before using the registration.

For chains first validate and flatten with gc_saves_routes,
gc_saves_flatten and gc_saves_hops. Validate intermediate shapes with
the registered game. Append each flattened path as above. Pass exactly
the first 2*count identity words to gc_load_select. Its one-based path
chooses gc_paths_plan. Zero selects an uncontinued report.

Each active plan needs three u64 scratch words per step and one u32
per selected step. Discard triples after planning. Retain the chosen
indices with the plan until the final row. Check valid before using
any output. Use gc_paths_finish for the registered target. Tag 6
means the two bool fields in tests/input_current.rs. Tags 0 through
5 are the scalar argument codecs. Operation 0 drops, 1 renames,
3 widens u32 to u64, 4 filters u64 through u32::try_from and 5
applies the named Fields step. The game binds all ids and transforms
independently of the incoming save.

## Prepare and PrepareLoad

Use shared/prepare.lsrk with paths, loadhook, argwire and their
generated siblings. In the single-module form enable loadhooks
and wire. Borrow a validated save and the registration's exact id
prefix. Use gc_prepare_begin with the saved shape, the registered
target shape, the count of queued arguments and the sealed-content
flag. A refused hook has stage 0. Stage 2 borrows the original save
directly. Only stage 1 drives the prepare callback.

Keep the chosen argument indices until after the final queued argument.
For stage 1 call gc_prepare_argument for current Args, the setup value
when there is sealed content, then each queued Arguments event. Write
to a private output buffer. Only use length when kept and code is zero.
An absent mandatory value aborts preparation. Codes 1 and 2 denote
short or invalid input, 3 a rejected shape or required value, and 4
short output. Retain the original bytes until the complete load succeeds.

For scalar and named Fields rows use gc_prepare_row after selection.
A successful removal from a column or resource sets kept to false.
Finish the remaining sections with the Saves reader, rewriter and
writer. Pass the first error or code zero to gc_prepare_ready. Only
stage 3 authorizes load_ready on a migrated candidate. Forward
continued, the resulting identity and any setup content loan.

## Resource capture sets

Use shared/capture.lsrk and shared/payload.lsrk. Generate
capture_ops.lsrk with oracle/base/capture_provider.py to reuse the
per-slot History operations. In a source join enable history. Keep one
ordered GcCaptureRow arena for the world. The schema id must be nonzero
and identify this registration, its slot order and its payload pool.
Use gc_captured_slot to establish each kind and content flag.
A present root has one claim. The hashed bit distinguishes an absent
hash from a cached digest of zero.

Exclude writers for gc_captured_hold. Supply a separate empty
GcCaptureSet and a private saved arena. Keep both alive together.
An ordinary cached hash stays in the world. Only a content hash
can accompany the captured root. On refusal the caller still owns
the live roots and can retry allocation.

With exclusive access use gc_captured_restore with a separate moves
arena and empty held set. A changed slot gets the new revision. Unchanged
slots keep their cached state and mark. On success retain the displaced
claims in changed rows until all installation work is complete, then
call gc_captured_finish before reusing the moves arena. gc_captured_drop
releases a saved set. Do not retain offsets across a release.

## Effective marks

Import shared/markcache.lsrk and the Store provider effective.lsrk
from shared. Allocate one GcMarkWord arena per active GcMarkCache.
Start a GcMarkRead with the world epoch, column, exclusive lower
revision and current revision. Advance the nonzero epoch on load
or restore. A caller can reuse the arena after ending all its reads.

Call gc_marks_append once per pair of aligned windows in ascending
order. Use 64 stamps for each side. Supply empty windows and zeros
for a missing side. Even a quiet window supplies its live membership.
Retain Store's page accounting around the word calls. A refused
append does not consume visits or advance the cache.

Call gc_marks_seal after the last word. On a matching read use
gc_marks_at or gc_marks_next for 0 quiet or exhausted, 1 removal,
2 effectively present or 3 invalid. Use a fresh gc_marks_begin
cursor per pass and keep present_only fixed. For page spans use
gc_marks_page with width 64 or 512. Code 1 carries a page number
and a half-open range within that page. Code 0 ends a scan and
3 refuses it. Refresh the read key at each access.

## Paged hash dispatch

Use shared/pagehash.lsrk and the sibling pagehash_ops.lsrk generated
by oracle/base/pagehash_provider.py. The source join needs Pages
and World and their Game Data dependencies. Enable pages and world
in oracle/shared.py only when both manifests are present.

After registration give each ordinary paged slot a GcPageHash from
gc_pagehash_new with its u64 resource id and one concrete kind.
Use kind 1 for the signed i32 to u32 map from tests/paged.rs, 2 for
Values with its ordered u32 loan, 3 for the registration Value and
4 for ResourceNested with its validated Data encoding. The map uses
a live GcPagedMap and its pool. The other kinds ignore that loan.
The nested bytes omit the resource presence byte. An absent value
borrows no payload and charges one byte. A cached zero is a hit.

Call gc_pagehash_clear before each mutable loan or replacement.
The result says whether a cached digest was present. A valid
gc_pagehash_call returns the slot digest and its publication and
charge information. An invalid result leaves the slot unchanged.
Continue to hold page and payload loans for the duration of a call.

## Session bake selection

Import shared/bake.lsrk and the Content projection bake_ops.lsrk
from oracle/base/bake_provider.py. In the source join enable content.
Use GcBakeCall for the registered game and its optional listing.
The description is the digest baked by the authoring tool. The
first and count fields are in rows of the six-word Content directory.
Keep the directory and byte pool immutable for the life of the scopes.

Call gc_calls_look_bake after validating pause and before publishing
the session. Supply the game's final description digest. A refusal
propagates the callback's code. A mismatched description returns 752.
Code 8 rejects an incorrect game, range or storage loan. Success with
provider 0 is an absent listing. Delivery skips this callback and
takes its constants from the LookRow. Provider 1 publishes only the
validated range and its description to the new scopes.

After override selection use gc_bake_read for the listing fallback.
A failed global read still has a dependency. A view read has none.
Use Content's decoder on the returned canonical byte interval.

## Borrowed pending directory

Import GcPendingRow, GcPendingRows and gc_pending_new from
shared/pending.lsrk and the six slice functions from shared/loanq.lsrk.
The host holds the initialized rows of its live directory across calls.
The capacity of the loan and the logical limit are independent. Allocate
the destination and event payloads before insertion. A payload is a
nonzero token into the same live typed event batch on every branch.

Use gc_pending_at_slice for a checked read and gc_pending_edit_slice for
insertion or replacement. gc_pending_remove_slice closes the gap.
gc_pending_copy_slice requires a distinct empty destination. With take,
the source count goes to zero only after a successful copy. A retained
copy requires the event owner to keep its batch alive. Ignore spare
storage beyond the active prefix. gc_pending_argument_slice replaces
the payload by rank among Arguments. Release old claims only after
the change succeeds.

gc_pending_push_slice inserts after equal ticks and returns the number
of arguments at or before that tick. A return of u32::MAX refuses the
whole operation. Set keep only for AdmissionKeepsHeldMove. For ordinary
admission a pointer replaces held pointers and a contact replaces only
its contact slot at the same tick, player and view.

## Paged instance keys

Use shared/pieces.lsrk. The page owner keeps one GcKeyHead per
capture and a non-rewinding u64 serial counter shared by all
comparable captures. Pack namespace and index in the high and
low halves of scope. Use gc_pieces_begin with the exact total u64
length. A zero serial refuses exhaustion. The owner must retain the
single live header through all claims. Never copy a header to fork.

For each nonempty input loan, give gc_pieces_write its own private
page with at least that much storage. Keep the returned GcKeyPart
and initialized bytes together. A zero serial refuses without
advancing the prefix. Seal the entire key with gc_pieces_seal.
An empty key has no pages. The original owner has one claim. Retain
additional claims through gc_pieces_share on the header. Each
gc_pieces_drop returns 0 for a stale claim, 1 while another claim
remains or 2 to release every page, including on an aborted capture.

Read with gc_pieces_read at an absolute u64 offset, lending the page
that covers it. Advance by the returned length. A zero before the end
requires checking the loan and destination. Compare two sealed keys
with gc_pieces_order. Codes 1, 2 and 3 mean less, equal and greater.
While the result is 4, lend the two pages covering the cursor offset
to gc_pieces_compare. Zero rejects the loans without advancing. Scope
and all bytes determine equality, even across different segmentations.
Deduplicate complete keys only after code 2.

## Capability binding and exclusive access

Import shared/factory.lsrk and shared/capability.lsrk. Assign each
registration a stable nonzero id. GcFactoryKey pairs it with the
known body and the EngineKey list presence and value. Compare with
gc_factory_same. Verify saved labels with gc_factory_name only after
selecting the registered body. The two counters share one concrete
type but have distinct constructors and separate state.

Call gc_capability_make for the selected body and gc_factory_bind
for the resulting slot. Keep exactly one GcFactoryGate per slot and
a unique key per live world. Assign each new world a fresh nonzero
u64 identity, including detached load attempts. Never recycle a gate
within one world or retain a loan across world retirement.

gc_factory_open lends an empty or eight-byte state image. Ticket zero
refuses the request. Pass the original loan to gc_factory_close with
the new word if any. Result 0 leaves a mismatched loan outstanding,
1 commits the word or accepts the empty image, 2 drops an unpublished
image and 3 releases a matching loan with invalid shape or binding.
A repeated ticket has no effect. Finish every authenticated loan
including on unwind. Each hook owns the decision on which changes
were already visible at the failure point.

## Loading active and pending content

Use shared/loadcontent.lsrk and the parsed and save_parser siblings
with loadcontent_ops from oracle/base/loadcontent_provider.py. Hand
gc_loadcontent_prepare one successful GcSavesParsed and its directory
from gc_parsed_read. The starts scratch needs two u64 per sealed
resource. The call extracts id and digest from content resources only.
Supply the type and value of the original setup argument and the
registration plan in Content's six-word format. A nonzero source id
holds the corresponding append-only directory and storage alive.

The caller supplies pending tick, id, digest triples in input order,
a private five-word table per active and pending item, computed
storage, codec scratch and one seen byte per source row. The result
owns the initialized table and computed prefix by association. Keep
the directory, storage and all those initialized prefixes together.
A refusal exposes its code, id, digest and actual digest when known.
Discard all private scratch on refusal. On success retain the work
counters and install the active values before handing over the session.

gc_loadcontent_admit advances the table in tick order with no further
resolution. Its result is the number transferred or u32::MAX on
refusal. The caller applies each due edit to its versioned world and
owns the mark. The table carries tick, id, digest, slot and position.
An active computed position addresses the computed prefix. Supplied
positions refer to the retained source.

## Publishing prepared content

Import shared/initialised.lsrk along with loadcontent, payload and
seal. gc_initialised_check applies Content's source preflight to
id and digest starts, pending triples and the six-word source
directory. A zero source handle has no bytes to charge. The
individual resolvers diagnose absent values. A source over the
combined distinct-digest limit returns 121 before setup.

gc_initialised_install takes the successful GcLoadContent result,
its immutable table, registration plan, source id and backing
bytes, and a fresh private slot arena, payload pool and cells.
For the Blob codec it creates revision-zero slots and keeps one
claim for every active or queued value. Repeated id and digest
pairs share the same root. On refusal discard the whole private
owner. On success the operation consumes the candidate. Publish
the returned GcInitialised together with its slots and payload
storage only when ready. The first session.active entries are
the installed resources. Keep the table unchanged and retain the
source owner for future edits.

Call gc_initialised_step before each input tick until it returns
1. Result 2 transferred one pending claim to its active resource
and applied the supplied revision. Zero signals a bad binding.
The active prefix now holds the new claims. The outstanding queue
starts at head and has session.pending entries. Release each
remaining claim when retiring the image. Use this transfer path
in place of advancing the five-word table separately.

## Per-read shared folds

Import shared/summary.lsrk and the read_ops and summary_ops siblings
generated by recording_provider.py and summary_provider.py. Allocate
one GcFoldSlot with a unique nonzero binding per function returned
by shared_fold. Hold the borrowed tag until that Read ends. Body 1
uses the Source u32 sum. Body 2 uses the ordered base-ten u64 fold
and an opaque tag. Both reject checked overflow.

gc_summary_begin takes the current scope's recorder and initialized
count. Always use its returned count. Code 2 asks for the ordered
column query, 4 gives a cached tag and value, and 7 refuses. For
each row call gc_summary_row on that invocation's GcFoldCall. Drop
the call on failure or unwind. After the final row, even for an
empty query, call gc_summary_finish. A 5 publishes the result. A 6
means that a nested invocation completed first. A 7 rejects the
completion. The caller retains the inner result across the outer
failure. Retire the slot with the Read.

## Reading a saved component into staging

Import shared/rowread.lsrk and the columnkind, kind, records,
shapes and values siblings. Resolve the saved game writer and
check the ordinal and duplicate key before decoding. Use the
GcColumnKind for that physical slot and its declared shape from
the same registration. Declare all Str and Seq capacity marks.
The read requires a record or enum root of the registered type.

Start each private batch with a zeroed GcRowBuffer. Keep its
Arena[GdsEvent] and owned text store with it. Supply four stack
words per open container. gc_rowread_decode returns a GcReadRow.
A zero reader code publishes its event range and text. Save that
range by column and ordinal. On failure neither initialized prefix
advances. Code 8 needs a larger loan. Code 9 rejects the binding.
Code 2 with why 5 means trailing bytes. Other Data errors carry
the cursor fields as in the original reader.

Call gc_stage_finish with the decode outcome. A successful commit
transfers the batch's values to the column owner. On cancellation
drop both prefixes. Never retain a handle beyond its batch storage.
Text events use at as an offset into the owned heap. Numeric events
retain the decoded bits. gc_rowread_encode writes from the retained
events and heap and returns the byte count or u32::MAX on refusal.

## Authored type directory

Import shared/listing.lsrk with records, shapes and the generated
data_shape and listing_ops siblings. Use gc_listing_empty and one
private Arena[GcListedType] per build. A declaration gives the
registered shape, description node, path and role. A path or key is
a span in the immutable text store with byte length above offset.
Role 2 names a parameter with a nonzero probe operation. Role 3 is
a table row. Role 4 names a look with a range of key spans. Only
parameter declarations carry probes. The caller must retain the
registered shape graph, text and dispatch bindings with the list.

gc_listing_add takes four scratch words per declaration. Append in
declaration order. gc_listing_export first checks the complete
listing and returns the original Content witness on refusal. On a
short scratch loan retry with fresh space. Publish the three-word
tool rows after Args and Input only when ready. Each key follows
its look and references the same description node. For the other
walks gc_listing_type visits the original declarations by index.
Run a parameter probe only when resolving the corresponding type.

## Registration identities

Use shared/identity.lsrk and the single frozen GcIdentity from
root_ops. The identity_ops sibling projects History's reader and
writer. The save header uses load_routes from Saves. Keep the
GcMigrations and its path pairs together through gc_identity_bind.
Pass the total directory row limit to reject a short reservation
before appending any row. Use u32::MAX for unrestricted growth.
Each completed registration gets a unique nonzero binding. Retain
the append-only Arena[GcIdentity] through the last reader. On a
zero binding discard the incomplete range. No previous range moves.

gc_identity_list exposes the declaration order, including invalid
direct continuations. gc_identity_probe reads only the prefix.
For adoption pass the identity from a successful full inspection
to gc_identity_select. A known result has independent changed,
accepted and continued flags. Read target only when continued.
A rejected identity stops before load. Equal identities pass this
gate even when registration will later reject a bad hook. Use
gc_identity_read for an exact 16-byte identity and gc_identity_write
for a destination of at least 16 bytes.

## Track values

Import shared/track.lsrk and the track_ops sibling generated from
Looks with sampling and lerp. Keep a GcTrackSpec and two equal
disjoint slices for each track. For kinds 0 to 5 the elements are
f32, u8, Quat, Pose, Vec2 and Vec3. Flatten array lengths into count.
Use byte storage only for kind 1 and empty slices for unused storage.
Pose uses translation xyz, rotation xyzw and scale xyz. Call
gc_track_storage before interpreting a loan from a declaration.

gc_track_finite checks the whole target. gc_track_sample_into takes
a copy of the value, a borrowed goal, a tick and a phase in [0,1).
Use precise for at_fraction. gc_track_splice edits the owner's
descriptor and both loans in place, with a separate borrowed target.
Pass phase bits and a positive duration. Status 1 means zero duration,
2 a nonfinite target, 9 an invalid shape, curve or phase. On refusal
the old track remains readable. On success retain the original curve.

## View anchor revisions

Use shared/anchorkey.lsrk and the generated anchorkey_ops with
data_shape. Share exactly one GcViewsIssuer starting at zero across
a session, including new views that reuse a ViewId. Retain the
issuer through every kept key. It is independent of the set of
views and must never roll back on put_back. Copying GcAnchorRevision
retains identity. Release needs no action. Never compare keys from
unrelated sessions.

Start each new view with gc_anchorkey_empty. The contiguous writer
takes six u32 words per row and a byte loan. gc_anchorkey_append
returns 1 on invalid UTF-8, 2 on insufficient storage and 3 on
exhausted or inconsistent identity. Only zero advances the public
prefixes and revision. gc_anchorkey_find returns the first matching
word offset or u32::MAX. With Views' typed pages instead, reserve
with gc_anchorkey_next and publish the token after the last write.
A skipped token is safe. Never reissue it. Retain a copy with the
rig key and use gc_anchorkey_same for optional identity equality.

## Publication declarations and shape lookup

Import shared/pubshape.lsrk and the generated pubshape_ops with
records, shapes and data_shape. Start a GcPublicationDirectory and
a zeroed Looks name table with six header words and three u64 words
per distinct name. Keep the table, UTF-8 loan, GcPublicationType
rows and declared Data graph alive for the lifetime of the build.
Supply the interned description node and a nonzero decoder operation
when binding. Binding returns the declaration index or u32::MAX on
refusal. It shares name numbers across all uses of the same text.
A declaration's shape and decoder remain independent.

After gc_pubshape_seal pass the distinct name count to gc_projection_new.
Retain the declaration index with each immutable value. Use
gc_pubshape_name before the projection lookup. It returns u32::MAX
if unavailable. A live name can switch declaration between frames.
Pass the value's declaration to gc_pubshape_read or u32::MAX when
absent. Result 0 is absence, 1 selects the requested decoder,
2 reports a shape mismatch and 9 rejects an invalid binding.
For gc_pubshape_export supply scratch space for the canonical wire
shape. Retain the full named declaration for equality and diagnostics.

## Typed page bindings

Import shared/blockbind.lsrk with blockbind_ops from
oracle/base/blockbind_provider.py. Keep one zeroed Pages pool and
Arena[GcBoundRow] together. Use a single block width and concrete
pair of key and value types throughout a pool. Use gc_bound_new
with the concrete entry size, then gc_bound_reserve with the returned
width before writing. A root of zero is a refusal. Grow both loans
between turns, preserving their prefixes. Only gc_bound_clone
creates a second owner. Call gc_bound_drop on each owner once.

Reserve one extent per physical page, including spare pages and
branches. Widths are 64 and 512 as in Pages. Each row has two
GcPagesCell fields. Tags 1 through 3 own u32, i32 and f32 values.
For tag 4 retain the immutable game value behind its word handle
until the last referencing root is released. The arena uses physical
leaf indices privately. Never retain one across a write or release.

Use gc_bound_read with the physical slot from the key directory.
gc_bound_put appends at len and otherwise replaces only the value,
returning a vacant pair for insertion and the old pair for replacement.
gc_bound_take removes a slot and returns the old pair. Redirect the
moved key to this slot unless moved is vacant. A tag 5 refusal
requires checking the loans, root, number of free pages, slot and
declaration. Keep the directory exclusive throughout the edit.

## Paged index tickets

Import shared/tickets.lsrk with blockbind and the generated
blockbind_ops and tickets_ops. The index pool p and binding pool k
are distinct zeroed Pages loans. Keep one Arena[GcBoundRow] with
k. Call gc_bound_reserve with width 64 before editing, including
after growth. gc_ticket_new takes one key tag for the index.
Only gc_ticket_clone acquires a second root. Release with
gc_ticket_drop. Never exchange halves between roots.

A private 40-word path belongs to a single lookup or edit.
gc_ticket_seek handles numeric keys. For a registered order use
gc_pages_seek and gc_ticket_key. The result key is a ticket.
Read it before the next edit. Borrowed keys of tag 4 use a stable
word handle to the caller's immutable value. An unbound cell's word
is a free link. Never pass a vacant cell to an ordering operation.

Seek in mode 1 for an edit or 5 for pop. Call gc_ticket_commit
with the same key and unmodified path. Use op 0 to insert if absent,
1 to remove and 2 to redirect an existing slot. Code 0 means no
prior value, 1 supplies the stored key and old slot, 2 requests
more space and 3 refuses. Discard paths on refusal. Only a
successful insertion or removal changes a ticket binding. The
result's counters report the actual directory writes and copies.

## Paged key comparisons

Use shared/ordkeys.lsrk with tickets and blockbind. Start
gc_ord_begin with a private 40-word path. Keep the same index
root, binding root, path and immutable query until the operation
finishes. Modes 0 through 5 mean point, edit, first, inclusive
range, strictly after and pop. Code 2 requests left.cmp(right).
Use gc_ord_number for u32 or i32, gc_ord_labelled for Labelled
keys, or the registered game comparator for that type. For
Labelled the key word selects a retained GcLabelled in values.
The stored representation includes the label.

Pass 1 for less, 2 equal or 3 greater to gc_ord_resume without
reversing the result. It handles the direction of the last-key
shortcut. Abort on a failed comparator. Do not commit the edit.
Keep the existing map poison rule around a failed mutation.
Codes 0 and 1 return a miss or the stored ticket and slot. Code
3 refuses. For edit or pop only, commit a successful search with
gc_ticket_commit before releasing the exclusive loan.

## Sparse presentation scopes

Import shared/scopetable.lsrk. Start gc_scope_new with four
private, empty arenas for links, rows, active page IDs and inactive
page IDs. gc_scope_get returns an absent row for a miss. The
global key u32::MAX has a dedicated field. For an entity the slot
remains stable across unrelated insertions. Check row.present
before reading its stage, epoch, key span, first mask, extra mask
span or explicit dependency span.

gc_scope_put accepts a present row for insertion or replacement
and gc_scope_empty() for removal. Keep the prior list allocations
until the edit succeeds. Transfer each span with its backing bank.
Retire any replaced spans once. Before publication reserve the
maximum number of page retirements with gc_scope_reserve.
gc_scope_compact consumes a group budget and returns the remainder.
It recycles directory and page slots inside the loan. To return
that space, build into fresh arenas with gc_scope_repack, switch
all four loans together on success and drop the old arenas.
Discard all destination arenas on failure. Set page_limit before the first edit to bound page
allocation. Set active_limit and inactive_limit for list budgets.
Pass spare_limit to bound the replacement list.
The default permits every whole page that fits one row arena.
Reacquire slots across
repacking. The old and new tables share the list ranges during
that move. Neither copy acquires a second ownership claim.

gc_scope_retained calculates the native Rust directory and list
charge. Pass the native Option<Scope>, RowKey and Dependency sizes.
The result excludes the separate global. Inspect arena lengths
separately for the K storage still in use, including free slots.

## Authoring description builder

Import shared/describe.lsrk and the describe_ops sibling produced
by oracle/base/describe_provider.py. The new GcBuildDescription
carries six committed counts and two state flags
beside Content's header. Keep the existing GcDescription handles
on the registered schema.

Provide private list, column, tool, node, member and asset word
banks of width 2, 6, 3, 9, 6 and 7 respectively. Names are a
table of text spans. Use count in the high 32 bits and offset
in the low 32 bits for ranges in bytes, name slots or members.
The caller owns immutable UTF-8 bytes and raw default bytes for
the lifetime of this build. Use all ones in u64 for an absent
column node or unbounded string or sequence.

Start gc_build_description with tick rate and chance id. Emit
children before parents with gc_build_intern. Pass each member
through gc_build_member before giving its range to the parent
node. Node tags follow the eight Rust variants in order. Item is
the leaf code or child, size the bound or array length, and
hint numbers use IEEE bits. Reserve a candidate node slot, one
end offset per prior node and scratch for the canonical nodes.
Retry u32::MAX after correcting an invalid reference or growing
the loans. Reuse an existing index on an equal node.

Use gc_build_list and gc_build_column in registry order. Append
tools with gc_build_tool, including the expanded look keys from
gc_listing_export. Append assets with gc_build_declare every time
the game's finalizer adds a declaration. Export with gc_build_export
after validation. Zero means no export. Keep the scratch and
destination separate. A positive length seals all six banks and
includes the final eight bytes of digest.

## Segmented save sections

Use shared/sections.lsrk at each Data bytes or section boundary
after reading the bounded header. Supply an absolute stream
offset and the exclusive stream end to gc_section_reader or
gc_section_writer. On write give the exact body size. Advance
with gc_section_read or gc_section_write using origin s.at.
Code 1 requests another loan. Code 0 completes the section.
Code 2 reports a short prefix at end. Code 3 reports a body
that cannot fit at the prefix offset. Code 4 refuses an invalid
loan origin, direction or interval. A refused loan does not move
the cursor. Use s.position for the last complete Data field and
s.error for the absolute error offset.

Advance the stream by part.walked bytes. On read retain
part.count bytes starting at part.offset in this loan. They begin
at part.first in the body. On write supply source bytes beginning
at s.done and advance that source by part.count. A loan may
contain only part of the prefix or include the next section.
Give a nonempty loan when progress is required. Retain the
input for every outstanding body. Materialize compact bodies
with gc_parsed_section on their own contiguous loan. After
the final field require gc_section_finished.

## Reader ranges

Import shared/depusers.lsrk and shared/banks.lsrk. Use gc_dep_key
with the tag and both words from Reads and a scope index. Reject
tag 11. Use those keys for every operation on this reader bank.
They have no byte tail. Keep both u64s of Look and the full tick
of Before. Start gc_dep_lower against the committed bank. For
exact readers pass the first scope to include, usually zero.
For crossed deadlines set before to true, use a Before key with
the prior tick and scope zero, and supply now. The lower bound
is the prior tick plus one with saturation.

Call gc_dep_next until it returns zero. One yields c.scope.
Two refuses a stale or invalid loan. Do not edit the bank or
reuse an epoch during the walk. c.probes counts positioning
comparisons. c.steps includes them and counts the matches,
plus the first entry past the deadline for a Before scan.
Charge the difference across calls, or the final total once.

## Paged presentation proof capture

Import shared/scopeloans.lsrk with proof and look_buffer. Use
gc_stream_begin once at the captured revision with a nonrewinding
serial counter. Supply u64 totals for physical Looks rows, scope
reads, pending breaks and group turns. Use the existing widths
of ten, four, one and two u64 words. Keep the captured revision
and the immutable Look pool pinned until the stream is sealed
or cancelled.

Give gc_stream_append one empty page descriptor and four private
output arenas. Each source loan may stop after any whole record.
At least one must advance. Retain the descriptor, all four arenas
and their Look pool together. On refusal discard the uncommitted
arenas and retry the same page. On success save the page in order.
Only gc_stream_seal makes the entire capture readable. Give
gc_stream_read the matching output arena and the absolute record
index. Kinds 0 through 3 select rows, reads, breaks and turns.
The return value counts whole records copied. Zero consumes none.

gc_stream_hold retains one claim for the complete sealed capture.
Drop each claim through gc_stream_drop. Code zero refuses a stale
claim, one preserves the other holders, two starts retirement and
three finishes an empty stream. On two, call gc_stream_retire on
every accepted page in reverse order with its original row arena
and pool. Use the same procedure after dropping an unfinished
capture. Keep a single authoritative mutable header and page
descriptor for each allocation.

## Game bundles and queries

Import shared/gameterms.lsrk with versions and fetch. Keep one
GcGameBinding per stored type in the immutable registry. Set
engine to zero for a game writer or one for an engine writer.
Both may be read. Use preselected page IDs from the World.
Bind a single backing per column and page. Term modes are owned
bundle value 0, read 1, optional read 2 and mutable 3. Pass the
live count separately from the length of the term loan.

gc_game_bundle takes an allocated live entity index and zero
through eight owned values. Supply exclusive Store pages and an
empty query stack. It checks every write before applying them in
tuple order. It hands all prior row claims to the caller for
retirement. On success the World publishes its break. The
allocator and break list remain with the World owner.

gc_game_query accepts one through six terms. Supply a live mask
and separate member output of one word per 64 rows. It acquires
Store fetch terms and intersects the required columns. Read
matched runs with gs_fetch_run and values with gs_fetch_find.
Use gc_game_replace for a matched exclusive term after retaining
any old payload needed for release. Mark changes at the World
boundary. Close with gs_fetch_close, including on early return.

## Scratch values

Import shared/scratchslot.lsrk and scratchslot_ops generated
by oracle/base/scratchslot_provider.py from world/scratch.lsrk.
Keep one initialized World word directory and two empty arenas,
one of GcScratchValue and one of u64, per World. Bind each type
key to its declared form before use. A Buffer has form 1, a
Leaking counter has form 2 and a Panics vector with a one-shot
clear failure has form 3.

Call gc_scratch_begin for the edit or tick and gc_slot_take for
each use. Status 1 refuses recursive use. Status 2 needs another
slot. Status 3 means counter exhaustion. Status 4 refuses an
invalid binding. Status 5 returns a caught clear panic with the
slot restored and its epoch invalid. Only status zero starts the
callback. Always give its ticket back through gc_scratch_return,
passing false on unwind. An escaping panic still poisons the Sim.

Use gc_slot_push and gc_slot_read on vector forms. Request an exact
minimum capacity with gc_slot_reserve. The limit caps the shared
word count. A failed growth leaves the old ranges intact. gc_slot_set
writes the Leaking counter or arms the Panics clear. Resolve all
access by live ticket. Growing another vector can move this one.
Keep these values out of the save, hash and checkpoint.

## LookPart readers

Import shared/lookdecode.lsrk and the rowread siblings. Construct
GcLookDecoder from one checked Listing entry. Use its hashed name,
concrete type token and declared shape with capacities. Name and
shape id can differ, including for a scalar wrapper.

For each action 1 from gc_content_part_next, pass its selected
reader, row name, key and payload slice to gc_look_decode. Start
with an empty GcRowBuffer, event and value arenas, a zero decode
count and a heap for owned text. Supply temporary stack words
and the checked row count as limit. Supply a distinct writable canonical byte slice as large as the
payload. Reject the part on false. The attempted decode counts
even if its result fails canonical comparison. Publish the entire
detached part only after the final action 0. Keep spellings and
original bytes with the part. Resolve each GcLookValue by type
token before lending any typed events.

## Message and Cue payload readers

Import shared/payloadread.lsrk with the data_codec and mail_ops
siblings generated by oracle/base/wire_provider.py and
oracle/base/mail_provider.py. Pass the message or cue payload
span in its own enclosing byte slice. No shape preflight is
needed. Start with gc_outread_begin and retain the payload owner
for the whole read. Each gc_outread_read returns a fresh GDReader.
After a failure the caller can continue from the current cursor.

Use operations 0 through 10 for Data's numbered scalar kinds.
The low bits are in ty, including float NaNs. Operation 11 takes
size bytes. Operations 12 and 13 read length and count. Operations
14 and 15 read bytes and UTF-8. Operation 16 reads a section.
Use gc_outread_child to get its independent cursor. Operation
17 checks the end of each finished reader. For bytes use written
and the ending position in that section. All offsets in errors
are relative to the current section.

A game supplies a named K decoder and constructor for its own T.
gc_outread_custom implements Delivery's Custom. It owns body and
name bytes in an arena up to the supplied total limit. Error 8
requires more storage, 9 rejects an invalid span or operation.
All other failures use Data's code, at and why. Release the arena
with the last returned value.

## Scratch proof bodies

Use shared/scratchrun.lsrk and scratchslot.lsrk. Generate
scratchrun_ops and scratchslot_ops with their provider scripts.
For Example and Delay, start gc_scratch_game with the delay
selector and game argument. Supply an initialized scratch
directory of 16 words and empty value and word arenas. Keep
them with the game through consecutive gc_scratch_run calls.

A budget of zero performs no work. Code 0 completes the budget.
Code 1 returns the first unequal pre-step tick and the number of
active keys written to the two-word diagnostic. Key 1 is Buffer
and key 2 is Leaking. Code 2 refuses invalid storage, a failed
step or exhausted clock. Discard that proof state on failure.
A divergence keeps the caller at the next tick.

## Game Derive

The four gdr_ modules in shared/ are byte copies of
[Game Derive's publication](../derive/EXPORTS.md). Use one copy of
Core's records, shapes and values siblings. The descriptor tests
exercise 33 layouts including both contact modes. Import GdrField,
GdrValue and GdrResult from gdr_fields. Keep the handle returned by
gdr_core_register with the declarations, names, types and capacities
for that registration. Pair gdr_stage with the trusted handle and
expected concrete type id. Reject failed reads before publication.
Run the game's named checks, then gdr_retain into private storage.
Retry a short text buffer before committing any event references.
Use gdr_encode to write and gdr_evolve for a declared field plan.
The import tests are deriverows_test and deriveconstruct_test.

## Adoption candidate and report

Use shared/adopted.lsrk, root_ops and adopted_ops from the roots
and adopted provider scripts. Initialize one GcAdoptSlot after
inspection and supply gc_adopt_register with the identity gate
result. Load only at stage 3. Supply the live detached GcSim,
empty exclusive report bank and total word limit to gc_adopt_load.
Pass the two full description wires when identity is unchanged.
The record rows use id, visited, migrated, changed, defaulted and
removed. The field rows use id, tag, changed, defaulted and removed.

False leaves both the candidate and report with the caller. True
processes that completion. Stage 7 forwards the original inspector
or loader error. Stage 8 formats the identity error. On stage 5
or 6 call gc_adopt_take into a vacant destination exactly once.
Stage 6 retains the report for indexed gc_adopt_change calls,
including after moving the candidate. Keep the report bank with
the result and release it after its final reader. Never duplicate
a live slot or its root handles.

## Typed staging and Store page install

Import shared/stagebatch.lsrk and the stagebatch_ops sibling from
oracle/base/stagebatch_provider.py. Keep the saved column triples,
physical kind table, declared graph, upcoming entities and page
addresses fixed for the lifetime of the staging. The World lends
its row bank exclusively. Start with an empty Store journal and
call gc_batch_begin with the batch size and the current used
prefixes. Supply the selected entity's ordinal, page, physical row
and generation to gc_batch_add. Never take that destination from
the untrusted row bytes.

Status 10 rejects a column before checking its ordinal. Status 11
needs the existing past-ordinal diagnostic. Duplicate refusal is
Invalid with why 100. Status 9 rejects the binding or transaction
and 8 asks for more storage. Other failures preserve the Data
reader's code, offset, reason, type and tag. Only success consumes
the key. The temporary source bytes can then be released.

gc_batch_cancel truncates the append-only row and event prefixes.
gc_batch_commit publishes all page entries through Store. A stale
version leaves the journal live. Keep the immutable event, text and
row bank with every referencing page until the last release. Read
back with gc_batch_encode after checking entity and page identity.
The caller still reserves entities and breaks and publishes those
with the installed pages while holding the exclusive World loan.

## Publishing handles, rows and hierarchy breaks

To obtain the next handles and page addresses from the World,
use shared/worldbatch.lsrk. Generate the World sibling with
oracle/base/worldbatch_provider.py and the column selector with
oracle/base/stagebatch_provider.py. The inputs module is for the
comparison driver only. Start from gc_world_new with a valid
World store. Lend the allocator, live page directory, typed row
bank and empty journal exclusively to one staging. Give the
loan a unique identity which stays fixed until close.

gc_worldbatch_begin reserves the handles and break capacity and
sets pending.open to one on success. A zero count is legal.
gc_staging_entity reads the predicted handle for each ordinal.
Supply contiguous page descriptors per physical column and a
first offset per column. Each page must be exclusively writable
and have a vacant destination for the selected entity. The page
bank must stay fixed through commit or cancellation. Use
gc_worldbatch_stage with the saved triple directory and declared
kind graph. This chooses a destination from the reserved entity
and returns the same status as gc_batch_add.

gc_worldbatch_commit checks every placement and the Store
versions before publishing any page, handle or break. On success
read the new breaks in order from the old break count. On
failure the same batch can be retried after correcting the
binding. gc_worldbatch_cancel releases a reservation without
publishing rows or breaks. Do not mix the low-level Transform
staging or a second World with a live batch.

## Editing retained resources

For ordinary Table, Blob and Seen slots, use shared/resourceedit.lsrk
with resourcewire, capture and the World operations generated by
oracle/base/resourceedit_provider.py. Keep an editor per live schema
slot, initialized with the slot's registered kind and body. Never
replace its serial on restore. The same owner must exclude readers,
captures, restores, replacement and other writers for the duration
of a successful mutable loan. The caller supplies the real reader
count and frozen state to gc_edit_begin.

A zero status yields a ticket. Reading through that ticket leaves
the revision, cached digest and payload untouched. Call gc_edit_assign
with a typed element index, the new value bits and the store revision.
Only the first mutable access marks the row. The length prefix stays
private. Use raw f32 bits for Table and one byte for Blob or Seen.
A shared value must detach even when the new bits equal the old
ones. A failed detach leaves the stamp set and the shared value
unchanged. Close the ticket with gc_edit_end, including on failure.
A still-shared value requires a fresh ticket before retry.

## Registration by list and local resource ordinal

Import shared/resbind.lsrk and the operations projected by
oracle/base/resbind_provider.py with records, shapes and resourceinfo.
Start an empty GcResourceBodyRow arena and a GcResourceTable with
gc_resbind_new and a nonzero schema identity. Register in physical
slot order. Each compiled declaration supplies a GcResourceSpec
with the list identity, local ordinal, resource ID and body.
Give gc_resbind_add the complete count for that list and the
registration's content slots and paged resource IDs. Reserve
enough space for the whole list. A refusal leaves the table
prefix in place. gc_resbind_seal rejects an incomplete final list.

The trusted registration chooses the body. gc_resbind_find checks
the schema, list, local ordinal, slot and id before returning that
body. Zero means no match. Retain the table with the schema and
its captured Worlds. The returned body selects gc_resbind_shape
and gc_resbind_about. Keep separate shape and metadata storage for
each graph. The name offsets in About refer to its types stream.

| Body | Declaration | Value |
|---|---|---|
| 1 | Table | rows of f32 |
| 2 | content-lifecycle.Blob | positional byte vector |
| 3 | Seen | positional byte |
| 4 | content-test.Blob | named byte vector |
| 5 | Ledger | named u32 vector with fallible destruction |

Only the first three can be passed directly to resourcewire.
The other two have their own registration and metadata. Keep
the concrete decode, default and disposal actions tied to the
registered body. A returned key does not change the type of a
Rust allocation.

## Integration game registration

Import GcCatalogGame, GcCatalogList, gc_gamecatalog_empty,
gc_gamecatalog_register and gc_gamecatalog_list from
shared/gamecatalog.lsrk alongside registration and data_shape.
The key is gd_fnv1a of the concrete type name in the suite
build, for example b"suite::games::Narrow". Supply a fresh
registration and retain it with the game. Registration leaves
the destination unchanged on an unknown key. The entry gives
the concrete argument key, tick rate, page width, list count
and four operation keys. Lookup by zero-based index yields the
shared GcRegisteredList and cue count. Missing entries leave
the destination unchanged.

Keys select the closed set below. Keep the fully qualified
names with the compiled bodies. For each of setup, tick,
present and view, bind the key for the concrete type name
followed by two colon characters and the operation name.
A default implementation still has a per-game dispatch key.
These keys belong to this build. Do not write them to a save
or treat them as Data shape IDs.

| Concrete type prefix | Types |
|---|---|
| suite::games | Counted, Opened, Leaky, Narrow, Bell, Orbit |
| suite::games | first::Ship, second::Ship, strict::Ship, other::Ship |
| suite::games | slow::Tuned, fast::Tuned |
| exact_game_drift | Drift |

The setup, tick, present and view implementations remain
separate. Order trial permutations stay with the order driver.

## World, Entity and Transform for game/physics/3d

Vendor [spatial.lsrk](shared/spatial.lsrk) and
[spatial_ops.lsrk](shared/spatial_ops.lsrk) together. See
[spatial_test.lsrk](shared/spatial_test.lsrk) for the transitive
record imports. The latter sibling projects Core's actual Entity,
Transform, pose composition, affine shear and resource digest code.
GcEntity holds index and generation as two u32 fields in that order.
GcTransform holds the local GcPose. A GcPoseFrame keeps the derived
pose and, for shear, a separate affine matrix.

1. Give gc_spatial_new a nonzero World identity and initial revision.
   Create the first image with gc_spatial_empty. Each image owns a
   separate node, cell and byte arena. Keep one published image and
   one spare. Use gc_spatial_begin to copy the published rows and
   compact the reachable bytes into the spare. The returned ticket
   belongs to that World. Do not mix the arenas of the two images.
2. Feed gc_spatial_entity the Store's actual allocation or removal
   including its generation. On reuse, remove the old generation first.
   Use gc_spatial_parent to change a link and gc_spatial_set to set
   or remove a local transform. A refused cycle leaves the link alone.
   Call gc_spatial_propagate with a separate stack before reading
   derived poses or accepting a changed hierarchy. gc_spatial_node
   validates both the ticket and generation before lending a row.
   Read parent only when linked and local only when posed.
3. gc_spatial_write copies a registered column's bytes with kind 0.
   Use the same type ID and entity with gc_spatial_borrow. Its start
   and size index the image's byte arena until the next edit. Borrow
   with resource true for World resources. Kind 1 takes the canonical
   presence byte and encoded value, and computes the engine digest.
   Kind 2 takes sealed or paged bytes and their registered digest.
   Kind u32::MAX is a miss. An unset ordinary resource still has a
   digest. Keep the concrete component and resource codecs with their
   registration.
4. gc_spatial_finish with accept false discards the candidate ticket.
   Acceptance checks propagation and the revision before switching
   the live ticket. Exchange the owned images only on acceptance.
   End all borrows before reusing a spare. gc_spatial_live tests the
   current image. An old ticket cannot commit a second time.

This is the World image for a spatial step. The game still supplies
its registered column codecs and the allocator's keys. The physics
consumer owns gathering solver rows and routing accepted writes back
to its simulation.

## Retained publication values

Vendor [pubvalue.lsrk](shared/pubvalue.lsrk) with pubshape.lsrk
and payload.lsrk and their imports. Pass a sealed directory and
nonzero game identity to gc_pubvalue_bank. Retain the declaration
table for the bank lifetime. Allocate separate arenas for claims,
payload cells and bytes. Use gc_pubvalue_next before a presentation
and gc_pubvalue_put with a declaration index, encoded data and
optional refusal path. A zero result is a refusal.

Keep the resulting key and its game together. Each current entry,
log entry or proof after the initial claim calls gc_pubvalue_hold.
Use gc_pubvalue_borrow and resolve the returned payload roots at
read time. Generation zero is a miss. Do not retain byte offsets
across a release. Drop each claim once with gc_pubvalue_drop. The
last claim releases the path and the value. The projection owns
the born serial and the registration supplies each named codec.

## Typed save migration directory

Vendor [stepbind.lsrk](shared/stepbind.lsrk) with data_shape.lsrk.
gc_stepbind_step resolves a registered operation number to its
type ID and encoded widths. Operations 3 and 4 widen and filter
unsigned integers. Operation 5 checks two Fields flags. Operations
6 and 7 convert Speed from seconds to ticks and ticks to milliseconds.
gc_stepbind_speed indexes the flattened route to version 3.

Pass gc_stepbind_apply the binding, ID and one source and destination
slice. Code 1 wrote a row, 2 filtered it, 3 reached End, 4 rejected
a boolean, 5 caught checked overflow and 6 needs more output space.
Code zero refuses a binding mismatch. Use read and at for the consumed
prefix and failure position. The caller checks trailing bytes.
gc_stepbind_default selects an admitted derived field writer by
shape, variant and field tag. Keep additional game codecs and steps
with their registration.

## Revision and engine::Marks for game/physics/3d

Vendor [activity.lsrk](shared/activity.lsrk) alone. Keep a
GcPhysicsMarks and one GcPhysicsEdit arena per index. Use a
nonzero store lifetime with gc_activity_new. gc_activity_begin
bounds the scan by owner, revision and slot extent. Zero means
refusal. Supply revisions strictly after since and no later than
through. gc_activity_mark ignores earlier marks. Give it the
slot's current generation, liveness and component presence even
for a removed row. Feed hierarchy and joint expansions with
gc_activity_carry after the game's equality checks.

Initialize GcPhysicsCursor with the issued ticket and next zero.
gc_activity_next visits ascending slot indices, ending at u32::MAX.
Kind 1 is an edit, 2 a removal or death and 3 a target without
an edit. Use alive to distinguish a removed component from a dead
entity. A targeted row cannot overwrite an outstanding edit.

Call gc_activity_finish with the final store revision on success.
Refusal keeps the candidates and original baseline for a retry.
gc_activity_reopen replaces the baseline after repair, including
a changed store lifetime on fork or load. Supply the saved Owed
set with gc_activity_carry during the next scan. A failed repair
sets rebuild. The game owns type-specific unchanged tests, joint
expansion and the initial full index build.

## Registration, EngineKey and Capability for game/physics/3d

Vendor [enginework.lsrk](shared/enginework.lsrk) alone. Allocate
the derived index, body buffers and solver roots in K and supply
nonzero handles in GcPhysicsWorkspace. A nonzero windows handle
adds the mesh-window capability. Use a fresh nonzero World lifetime
for each registration. Do not reuse a retired identity. Initialize
with gc_enginework_new and call gc_enginework_register with the
spatial list from gc_enginework_list, the rolling flag and the
workspace. Success moves the roots into the registration. Use
gc_enginework_owns for column access. The mesh key owns no list.

Start with gc_enginework_idle. gc_enginework_take requires an
initialized kernel and moves the workspace out for one step. Do
not copy the resulting loan. Test the World and ticket with
gc_enginework_live. Pair every successful take with exactly one
gc_enginework_return, including refusal, cancellation and unwind
paths. Return false in the accepted argument on failure. This keeps
the workspace for a rebuild and preserves the accepted revision.
After the last step use gc_enginework_retire with an empty workspace
and release the returned roots in their owning arenas. Core never
dereferences a physics solver root.
