# Looks integration

Append join after base, shared, motion, content and their dependencies.
The frozen GcOwner has a
key range into canonical bytes. The view and frame owners must keep that
range alive while the row or log entry is visible. GcPhase is constructed
from checked 16-bit phase words. Content supplies a sorted typed bake
directory. Its payload slots do not identify projection shapes or hold
runtime claims.

## Joining the session

Use gc_looks_default for each store. Lend persistent u64 rows (10 words
per slot), log (8 per entry), u32 sorted slot indices and a u32 free
stack. A GcLooksKey span refers to immutable canonical bytes. Keep the
same loans and their contents through the batch. Supply a distinct
ten-word scratch entry for each staged edit. Values must be interned by
the game's equality rule. Each occurrence transfers a claim. Use
gc_looks_prepare, gc_looks_stage for declarations then removals, and
gc_looks_publish. If preparation fails, gc_looks_abort yields those claims
in reverse order. gc_looks_retire transfers one at a time and advances
before drop. Retry after a failed drop. Reserve at least two releases per
edit. The frame must reserve its projection, deadline, dependency and
break deltas first. Publish the detached projection together with the
row root. Call gc_looks_restart_step on begin, clear and restore.

## For the lead

For src/publish.rs the declared graph and GcPublicationDirectory now
drive registration, lookup, type matching and decoder selection.
A projected value pins the declaration ordinal with its typed payload.
The native game supplies a Shape callback and its wire, member names
and type names. There is no complete build-time list of declarations.
Please supply the per-game table of names, interned description nodes
and concrete decoder operations, including distinct custom operations
for the same named shape. The bridge currently uses the shape offset
as a local node and one custom operation slot bound by the requested
Rust type. A read builds a detached directory to admit a previously
unseen request without editing a saved projection. This copies the
retained description graph. The public shape() result also needs the
original typed metadata, capacities, retired tags and default callbacks.
A canonical wire export cannot reconstruct those fields. Preserve
absence without invoking the requested shape or decoding.

For src/looks.rs use a common session slot for each immutable key
in the publisher, Indexed map, log and proof clones. The public Rust
Owner::Instance has only a scope and Rc<[u8]>. Its constructors and
patterns permit no header token. The live comparison therefore has to
capture both keys for the duration of the read and release them at
its end. K compares whole keys via shared/pieces.lsrk and reads
split ordinals. The Rust Rc still pins original bytes. We need a
producer that hands all four owners the same serial and retained
GcKeyHead, calls gc_pieces_share on each transfer and retires the
pages after the last gc_pieces_drop, including failed preparation.

For TrackValue, shared/track.lsrk handles all six built-in types and
nested arrays in the native bridge. Custom TrackValue::is_finite
and Lerp::lerp bodies still need registered operations for each game,
including the observed short circuit order for custom arrays.
GcTrackSpec and the flat loans are bounded by u32. The normal shared
sample can refuse fixed-point overflow. The release fallback uses the
existing wrapping request and interpolation path. Fault-injected
debug samples also need the existing seeded requests.

For src/publish.rs please supply a per-game immutable publication table
with loans for the static name, Rc bytes, shape function and refusal.
GcProjectionValue.value names the whole object. The current native
bridge still has to retain the typed objects through the last log read,
including for a proof clone. The table also needs dense IDs for every
static name a game may first publish on a later frame. The adapter
currently interns names on first use and retains the registration
until the projection drops. A sealed name manifest would let the K
owner reserve its final extent before opening any slot.

The shared projection now drives the Rows lifecycle. For src/looks.rs
we need to tie gc_projection_copy to the original game payload claims.
GcProjectionValue.value is a u64 key. It cannot loan a Published stored
in an arbitrary LookValue or retain its Rc bytes and refusal by itself.
A withdrawal needs its name before retire and a set needs its value
from the committed Looks slot. The native bridge still performs those
typed conversions. gc_projection_begin uses wrapping addition on old
serials. A checked failure at MAX would need an explicit overflow
status if a producer could advance past the last checked Looks serial.

The transitive record probe now accepts the GcStatus dependency.
The production and replay joins use the new Game Data prelude.
Looks uses the lead's shared providers in manifest order. No change
to the shared declarations is requested for this specialization.

For src/looks.rs the shared GcLookBuffer holds one u64. We still
need a per-registration payload representation with construction,
clone, replacement and ordered release for non-Copy values, including
aliases with observable Drop and panic. GcLookBox and gc_look_typed
return words. A caller of get::<L> needs a loan of the live L and
its optional predecessor. GcLookRule and GcUntilRule need the game's
comparison and deadline bodies with shared mutable state and unwinding.
The built-in lerps are covered. Custom Lerp needs the game's body too.

GcDeclaration and GcResolved operate on one arena of word slots. For
the live Indexed map we need sparse slot reservation, predecessor and
successor lookups for ownership, staging and rollback across scope
handoffs, plus capacity, failure and comparison controls. GsPreparedBanks
stores sorted key projections and slot/version. It exposes exact find,
without the neighboring owners or a way to invoke a game comparator.
GcInstanceKey interning works for the closed case. The live Rust
Owner::Instance exposes shared key bytes, so it also needs key loans
and claims spanning prepared maps, frames and retained logs.

GcLooksStamp, GcLooksArrival and GcLooksLife are private to the Looks
group. No copy of another group's type is needed. The frame bindings
now consume these records from the generated ABI. Keep the PLAN join
for integration. oracle/graph.lsrk imports the records by name to
exercise the same public types across files.

For src/publish.rs the GdsGraph reader and writer cover Data events.
The overlay now uses them for primitive values and fixed arrays of
primitives. To remove the remaining Rust, please supply a producer
for each custom Data declaration, including default and named fields,
About metadata, alternate encodings, callback refusal positions and
construction and rollback of owned T. Matching a Shape alone cannot
select a decoder. A game can intentionally reject otherwise valid bytes.
GcTypedLook returns a u64 and cannot loan a Published with its Rc byte
claim, static name, lazy shape callback and optional refusal. We need
that projection and its retain and release operations across both the
live list and the ordered change log. Formatting also needs the game's
exact Shape Debug and DecodeError Display fragments.

The group now compares the actual shape rows, including names. A
wire shape omits names, so it cannot substitute for the live declaration.

The ff3c572c and d45a2a5d3 handoffs cover immutable values.
Frames supplies a stable
interned u64 token for immutable values with one claim per declaration and releases the
returned token after each gc_looks_retire. The current specialization
compares tokens. A producer whose equality can change under a shared
reference must supply the comparison instead. Content must assign unique
shape IDs under Data shape equality, independent of capacity.

At integration revision 49a000de2, the group ledger accepts all
eleven Looks rows with the newline convention. The replacement for
the old spare fixture uses spare_index.lsrk and is replayed at rung 2.
Keep the split cleanup functions and super::looks_skip qualification
when collecting older snapshots.

The native owner uses gc_projection_publish, which calls
gc_looks_directory_project with the prior birth and dense ordinal. The packed K projection uses
gc_looks_projection_step with eight-word descriptors and a bounded
text loan. It supports a compact birth table as well. A failed
prepared edit abandons the candidate.

The lead confirmed the paired vendor/game/data/text.lsrk and
digest.lsrk snapshot at cbfeab835 for the standalone definitions.
Looks has no private vendor directory or STALE-BASE.tsv entry.

For consecutive integer keys, lend gc_looks_index_batch a zeroed
six-word header followed by two equally sized u32 bitmaps. Keep the
same loan and key extent between calls. A range must be nonempty,
entirely absent on insertion or entirely present on removal. Delay
leaves one replay pending until the next successful edit. Held uses
one such index per 256-key entity band, plus user and instance maps.
This covers membership and replay work for the fixture. The generic
frame producer still needs its own typed storage and user mapping.

K scalar track reads now return GcLooksScalarSample. Check overflow
before taking value. The native request uses action 3 for the same
failure. Passing mode 4 skips the debug-only check for release.

The aa1a78cb3 integration adds a two-bank Frames owner.
oracle/edges_frame.lsrk joins its implementation and Reads with Looks,
exhausts the log reservation after interning the replacement, verifies
rollback of the token and retries. The table for mutable game values
and the Data declaration producer remain outstanding. The lead confirmed
that its CSV is derived, leaving this ledger authoritative for these paths.

The native Looks and publication logs now use gc_looks_log_probe.
Pass [0, len) with resume false. While action is 1, use the returned
first and end and lend the serial at index with resume true. Action 0
returns the first retained index. Action 2 reports checked overflow
and action 3 rejects an invalid range. For reads, bound is the reader's
last serial. For expiry, bound is the new presentation serial. Preserve
the same log and bound until the probe finishes. The checked reader
entry is gc_looks_cursor. The low-level gc_looks_starts_over predicate
assumes a cursor for which adding two is representable.


## Native state and loans on Update 6

Keep one GcLooksStamp per slot. Zero is the absent scope tag, including
an overlay claim in the current epoch. A retained key without a claim
leaves its stamp alone. A matching right neighbour takes precedence
even if its scope is absent. K updates the GcLooksLife candidate on
commit. The adapter installs it after the requested payload exchange,
preserving the order around a seeded late clone failure.

The standalone batch ABI starts with an empty GcLooksBatch. Lend one
initialized GcLooksPending per enqueue. Action 1 stores a value slot,
action 2 indexes the separately retained static names. Feed successive
windows of the same rows to gc_looks_dequeue with their absolute base.
Action 3 resets the batch and permits release of both buffers. Invalid
windows leave the cursor in place. The pending index is u64 even when
the loan does not span the entire queue.

Each GcLooksField identifies its field and type names in the concatenated
name bytes. The field begins at first and the type follows it. A variant
stores its name as the type and its discriminant in the node argument.
The record or enum ID and the field tag remain distinct. The declaration
lives through comparison and refusal formatting only.


## Closed scalar history on Update 7

Pass gc_looks_scalar_history a canonical instance key and a sequence
of u32 values widened to u64. MAX omits the key. Each presentation
declares one instance and projects its value under the same name.
Reserve six u64 output words per edit. A capacity of three payload
slots covers any sequence. One slot covers an insertion and identical
repeats. On false discard the output, including any prefix already
written. No arena survives the call.

The first four result words hold current, visible predecessor, typed
publication and publication birth. Missing values use MAX and missing
birth uses zero. The last two words hold changes in presentation order
within the two-frame window, padded with MAX. MAX minus one means
withdrawal. The pending log owns a separate claim on an immutable
payload. The instance key is released after final retirement.
The provider scope and type are fixed for the duration of a call.
This is one game specialization. A live open game still needs the
type-specific providers requested above.

## Built-in interpolation, deadlines and scalar directory

The scratch overlay passes typed arrays to gc_looks_mix only for interior
Track samples, including eased zero and one. The built-ins are f32, u8,
Vec2, Vec3, Quat and Pose. Arrays recurse through their element type.
The default method still calls the game's Lerp for other types.
gc_looks_until takes an empty or full box, a Still or Tracks rule and
the typed track prefix. The derive supplies those fields before commit.
A successful zero deadline is distinct from absence and overflow.

gc_looks_scalar_history now pins a second key claim until final
settlement. Its prepared map stores slot and birth. It charges one
lookup per edit and replays insertions and withdrawals. Supplying five
extra result words returns lookups, replays, visits, copies and allocations.

## Registered publication values

gc_looks_encode and gc_looks_decode use the game/data leaf tags 0
through 10 for bool, integers and floats. Set array for a single fixed
array of those elements. Supply one u64 per primitive, low bits first,
and the exact byte extent. The writer canonicalizes NaNs. The reader
retains the input bits. Successful decode returns zero. Failure returns
the byte position in the upper half and a reason in the lower half
(1 short input, 2 invalid bool, 3 trailing bytes, 4 invalid layout).
Discard detached storage on failure. Only the concrete implementations
in the scratch Data crate supply these conversion hooks.

## Projection lifetime

link.lsrk uses shared/projection.lsrk through the lead's source join.
oracle/link.py obtains the directory sibling from projection_provider
and generates native owner methods that lend the same two roots and
cell arenas to those K functions. A preparation copies the committed
root. Foreign look IDs never request an erased withdrawal. Pending
sets carry u64 slots and resolve after the Looks rows commit. Reservation
allows at most one new name per pending operation. A new prepare drops
the interrupted attempt. Seal accepts only a drained candidate.

The live adapter uses gc_looks_link_next to request the next name or
committed slot. Change returns the counted directory operation and
any moved name. Apply resolves one operation through the shared
provider. Do not release the old immutable table during this loop.
After draining the batch, call gc_looks_link_bind for consecutive
ordinals until it returns 3. It returns 1 for a retained Publish and
2 for a withdrawal. The new table holds the current values first and
the two-present log next. Only exchange tables after a successful
seal. Reads use gc_looks_link_find and gc_looks_link_range. A saved
proof copy uses snapshot and restore with the u32 maximum for the
header and ordinals below the returned extent for the committed cells.
