## For the lead

At 2eb275736a the provider comparison passes. Content imports
initialised, loadcontent, parsed and capture in restore.lsrk. The
supplied Blob case now admits a save, applies a pending edit and
restores a checkpoint entirely in K. Open content.rs still needs
gc_initialised_install for codecs other than the supplied Blob
(codec 11), plus typed setup, source and maker state and a way to
publish the resulting slots into the same live World across calls.

For authoring.rs, describe now owns interning and export with
ordered asset declarations. The checked tool pass binds actual
shape bytes to interned nodes through listing. gdr_core and pubshape
publish the exact.authoring.description wire shape. An open game
still needs its concrete Authored visitor, probe and decoder bindings,
and the mappings from Shape and About to the nested Node graph.
Please expose a registration per game with those bodies and the
per-type publication name, node, codec and lifetime. The derived
Core description alone supplies no game-specific field callbacks.

Content consumes the argument and payload interfaces from shared/join.
The independent module check links the published files as sibling
inodes and imports each public type and operation from its owner.
The aggregate uses the same bodies through oracle/shared.py. Include
the local production files in join order. History supplies the
apply and restore-input declarations in the standalone adapter check.

GcLiveSeal imports GcBlobMaker, GcMakerInput and GcSealedSlot. Its one
slot accepts the repeated-byte maker or an identity resolver and retains
an immutable root across capture, open, restore, fork and release in
a separate native owner. The portable replay uses a detached pool.
The live Cargo adapter still needs the original type to satisfy
World::resource and retain pointer identity. Please supply a binding
between the World pool and the slot in each ResourceCapture,
a typed projection from a GcPayload to a game resource, and a release
operation tied to ResourceCapture retirement. For open resources we
also need a registered type's Clone, drop, codec and maker operations
with the resource ID and schema lifetime. A packed root token on its
own does not expose a borrowed Rust value.

The closed Ordinary game uses tag 2, the shared setup and tick bodies
and the u32 wire codec for Args.bytes. The live adapter passes the
four-byte argument through K before invoking the typed maker and
again on load. The registered game decoder still converts to its
concrete type. NoContentSetup and the computed games have different
setup and tick bodies. The supplied calls provider cannot dispatch
them. Please expose a stable registration binding to each concrete
body and to its argument codec, including non-scalar shapes, Wire
evolution and captured setup state. A list ID cannot distinguish
Ordinary from a computed game that uses the same Blob declaration.
Keep pending input and argument ranks paired in History.

The authoring bridge now binds the lifecycle list's Blob and Seen to
resourceinfo via explicit body keys 2 and 3. Shape, About, field and
wire operations supply their nodes to the actual Description builder.
The three published bodies do not cover content-test.Blob or the
engine columns. Please add a per-list binding table for all compiled
resources with field and default encoders and nested About children.
The authoring bridge also binds Ordinary using the originating list
module including its package prefix. K verifies the compiled IDs
and member counts and writes the Args wire shape. Wire omits names.
We still need the registration to expose the record and field names,
units, defaults, hints, resource Shape and About, tool entries and
asset finalization for each compiled game. The typed bridge supplies
the Ordinary spellings from Named and its compiled field. Other games
still need an explicit binding to their own lists and game tag.

For look_rows.rs the explicitly bound Listed fixture now feeds its
checked declaration to gc_look_decode at the selected Part row.
The typed constructor receives the decoded event value. The shared
reader has no operation for an effectful custom Data implementation.

The closed Style constructor uses shared/held and shared/values to
build a sorted loan with canonical bytes. The presentation bridge
retains a single conversion function for its concrete Rust type.
Generic LookPart readers still require an authored declaration token
per type, its exact decode and re-encode callbacks including side
effects, arbitrary payload storage with Clone and drop, and retained
directory loans across Rc clones. Two declarations can share a name
or a wire width. Neither identifies a concrete type. Shared diagnostics
now owns E0751 through E0754 text and typed receipts. Please expose the
borrowed versus owned string distinction when projecting a receipt.

For look_read.rs the shared bake admission result now travels with
the static listing and drives gc_bake_read. Delivery and overrides
keep their separate providers. A named Style declaration reads
through the same checked event decoder as positional Style. For
other types the shared bake returns a byte span. Please supply the
concrete Data reader and Clone operation with that declaration.

Look reads now pass active or outside Look triples and the current
faults through the published Reads recorder. K owns deduplication
and the decision to append. Rust converts the new entry into the
mixed dependency list owned by Frames. To retain that storage in K
across callbacks we still need the same live recorder loan as Frames,
with enter, leave and unwind integrated into the present driver.
Please publish the registered LookRow conversion and bake operations
per authored type, and the delivery hook for raising an owned Fragment.
Release Wasm currently calls the existing panic bridge.

## Lending the stores

The caller lends a live prefix of the six-word directory, its byte store
and extra capacity for a write. Word fields in order are row hash, key hash,
byte start, spelling length, canonical length and stable typed slot. For a
source the row hash is the digest and the key and spelling are empty.
Publish returned counts on success. Never retain byte slices over a write.

A supplied-plan record is six words per initializer in registration order.
The closed Blob handle table is five words per row in active / pending order.
For a live session, lend a generated row array and an exclusive window
to `gc_content_offer`. Its returned root receives the opaque game value.
The all-ones sentinel requests more capacity with no edit. Pass the
same rows to `gc_content_latest` and `gc_content_take_due`. Commit the
latter cursor with the requested transfer. Recycle the vacated slot
only after relinquishing its typed value.
Give `gc_content_initialise` a detached candidate and supply all starts
as (id,digest) pairs, followed separately by restored (tick,id,digest)
triples. On success a world may consume the candidate.
`gc_content_publish` installs one u32 into a versioned resource slot.
`gc_content_admit` returns the number of pending rows consumed. The caller
subtracts this from the live pending count. A nonzero code on a resolve
does not publish the value. Preserve the reported work on failed live edits.

For presentation, give `gc_sim_lend_look_rows` the prior bake on first lend.
Its changes are (row,key) pairs. The reader returns dependency information
even on a miss. Only global and entity development reads retain it. Look
providers own the byte store and retain the root through a read.

## Limits

Typed registration and resource storage remain open. See BLOCKERS.md and
README.md. An id, digest or offset is never a host pointer.

## Integration at 57ddbe47c

The standalone join includes the shared reader, codec and shape paths from
base/data.join once, skipping those entries in Delivery. The computed and
supplied entry points fill a six-word registration descriptor. The dynamic
adapter supplies a checked closure-table index and uses the all-ones u32
marker for a slot and codec that the game has yet to assign. The registered
game owns the dispatch. A closed plan must resolve these markers before
calling the specialized K initializer.

The aggregate verification at this merge stops at tree/batch.lsrk:114
with LSR0105. The call site expects u64 and now receives GcPoseCount,
as already described in LEAD-NOTES.md. No changes were made to Tree.

## Integration at 9a723f226

Tree now checks the overflow bit and reads the count field. The 140-source
aggregate passed ../check.sh build on both targets with compiler 2f0700f0.
The previous Tree/Pose build issue is resolved.

## Receipt at 9a723f226

The content receipt at that merge used 2f0700f0. The independent ledger run
`python3 ../oracle/ledger.py --groups` at 9a723f226 stopped on Delivery's
378c10b8 receipt before reaching Content. The aggregate production build
succeeds. The content paths, source line counts, runtime trace, vector
hash and unchanged tests were checked separately. No declaration edit
is requested. The no-content setup case needs the checkpoint owner's
trace before the test file can be credited in full.

## Request interfaces on 2f0700f0

No shared type changes. For an open game, pass the ordered six-word
descriptors and starting pairs to `gc_content_setup_request`. Start in
state zero with no failure. Resume with the returned next state and the
operation's failure bit. Action 1 checks the source, 2 calls the indicated
hook with the selected start, 3 prepares a session and 4 checks pending
edits when no session exists. Action 5 discards the staged roots and
returns the original failure. Publish only after action zero.

For a read, let `gc_content_provider` choose a directory. Retain the
returned dependency before dispatch, including on misses. Pass the
result to `gc_content_read_request`. Zero issues no operation, one asks
for a typed decode of the byte span, two asks for a clone of the slot.
Feed success to `gc_content_read_complete`. The transport ABI uses four
words per entry, holding type and key hashes, then payload and spelling
spans. Unpack returns offsets into the input and pack takes offsets into
the supplied pool. A span packs length above offset.

## Combined validation after the request protocol changes

At 9a723f226 the 140-source build with these six Content files passes
native64 and wasm32. Lean approved 4,927 of 9,050 sites per target.
The group ledger command still stops on Delivery's prior compiler pin.

## Audit at aa1a78cb3

The combined ledger now accepts each group's receipt separately and
normalizes the group's wc -l counts back to the assignment counts.
Content reports 3,711 newlines across nine files. The lead's aggregate
uses 3,720 assigned lines. The group receipt is written to the run's
scratch directory. No source or receipt in the checkout changes.

History now implements `gc_checkpoint_open` on GcSim and a pin table.
The Rust game in tests/content.rs lines 245–252 still opens its typed
roots through Rust without entering a Content binding. See
repro/checkpoint.py. No shared type changes requested.

## Independent review at 2cd2451f3

The combined content join at this merge had 70 files. The two additional exports
are gc_content_command_tool and gc_content_extent_text. They borrow the
tool role list or the extent traversal and write the diagnostics to
caller storage. The former returns the all-ones sentinel when exhausted.
The latter returns the all-ones sentinel if it needs more capacity. A
failed writer may have written a prefix. Retry with a fresh buffer.
No shared record changes are needed. The checkpoint limitation is
unchanged. The release Rust probe covers the bake adapter, with K
presentation scopes tested separately. The look_read.rs row stays
partial for the missing whole-game release integration.

## Integration at 3b5476346

The two new provider files bring the group join to 72 files. The
group and the aggregate use the same declarations, with no private
vendor copies. The receipt for 9d7587d8 covers the updated join.

The 186-source aggregate passed both targets without RUST_TREE.
Lean approved 6,389 of 11,543 sites per target. The adapted Rust
core library also passed the release Wasm type check. Running the
complete typed game on Wasm still requires shared buffer linkage.

The combined ledger failed on the first group. With 9d7587d8 active,
`python3 ../oracle/ledger.py --groups --newlines` reported
`AssertionError: ('delivery', '2f0700f0c59dbe568fb89bcc0548a577065dcede')`
before reading Content. Please renew the Delivery receipt or account
for the Update 3 to Update 4 transition in the group summary. Content
matches the active pin and all nine paths in GROUPS.tsv.

## Update 6 validation

The independent 202-source production join at b6a8643bd7 plus Content
da4d28eb0e passed native64 and wasm32 verification and release builds
with compiler 335a4d45. Each approved 6,908 of 12,535 checks. The group
ledger passed for 166 rows. The aggregate import probe still fails as
described above. The Content check guards the pin and both binary
hashes, recorded as laser_sha256 and lean_checker_sha256.


## Shared provider validation

The aggregate at e8e8008207 with the Content join passed on 3214567e49
without RUST_TREE. The change to oracle/imports.py in 1c8318c03b
resolved the earlier GcStatus probe failure. The 230-source join
approved 7,255 of 13,035 checks per target and exported all 873 Wasm
functions. The native GcLiveSeal specialization builds separately.
Use shared/join once and leave native_owner.lsrk out of the flat join.

## Setup, codec and registration integration

At 03cc742837 the aggregate build used 245 sources with all 884
Wasm exports and 7,426 of 13,363 checks approved on each target.
The group join places ordinary.lsrk before registered.lsrk to share
the game tag. The aggregate already has the Game Data wire operations
through History. Only the standalone group needs to append the lead's
wire error projection. The two sibling Game Data modules both provide
GDReader, so our import check uses two separate test entries.

## Diagnostic integration at aa4e82d684

The Content join includes fragment.lsrk. It consumes GdsNotes,
GdsFragment and their constructors from records.lsrk and diagnostics.lsrk
through the lead's shared projection. The storage contains the sentence
followed by the body of Refusal::write. Pairs are valid only on a
nonzero return. Their text tag borrows the static name supplied by the
caller. Delivery passes an empty development sentence. A byte-short
attempt publishes no argument slots.


## Load roots

The updated join ends with seeds.lsrk after session.lsrk and content.lsrk.
The new binding uses the existing GcContentQueued layout. It returns
the live prefix length and leaves root indices relative to the original
loan. The host can retire this metadata after pending edits are
resolved. No new shared declaration is required.

## Content at 31a620780c

The production join adds resource.lsrk, style.lsrk, look_error.lsrk
and tracking.lsrk. The group projection includes Reads via the lead's
recording_provider generator with the existing GcEntity from types.
In the aggregate use Reads directly, as for the other recording clients.
GcLiveSeal is built separately. At 9de89d5fd3 the clean group check
passed all 591 main K cases, ten direct import tests, 243 targeted
faults and both controls on each of 68 adapter entries. Cargo reached
62 entries. No partial source changed status. The remaining interfaces
are listed at the top of this file.
