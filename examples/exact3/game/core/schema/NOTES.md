# Schema join

Use the lead's base/join once. Schema uses fixed-width ids and offsets.
The schema freezes a first tracked list, ordered saved, resource, content
and capability slots, list bases and list owners. Descriptor storage
and workspace must remain separate until publication.

The production join consumes GDReader, gd_schema_node and codec operations
from delivery, which precedes schema. Do not add a second copy.

## Joining schema

The [storage contract](README.md#storage-contract) describes the
descriptor transport. Give gc_schema_new eight u32 words per descriptor,
including maker responses, and keep the parsed name bytes with the
published table. In a describe-only call omit maker rows and pass zero
for makers. gc_schema_check_layouts uses a separate workspace of at most
three u64 words per input byte for the ordered shape stream.

For a registered column call gc_registration_plan_rows with count,
remaining byte length (u64), 64-row Kind page_bytes(), aligned payload
offset and 12 writable header bytes. A refusal publishes nothing.
Zero written on success means an empty run. Otherwise pass the
returned prefix and the original bytes to the store's typed reader.
The store uses 16-byte slots on the 64-bit reference hosts. The Wasm
replay models that producer.

For structural inputs only, gc_registration_read_rows needs eight u64
words per preorder node including enum alternatives, one u32 capacity
per node (all ones for uncapped), and scratch equal to the input length.
Only GDReader.code zero publishes written. Set store_run=true to model
a standard saved run with the two layout values above. Plain structural
data uses false and two zeroes. A game-defined reader must process its
original bytes, even if a structural reader would refuse them.
The production group needs no additional frozen declarations.

## For the lead

**Declarations at 2eb275736a.** The Shapes comparison holds the
single resource, replaces it, restores the pin, reads both claims
and retires the displaced owner. It checks the restored bytes
against a real Sim restore for both paged and ordinary registration.
To remove the remaining host step, supply the live ResourceNested
slot loan, its concrete constructor, encoder and paged difference
function, and link its schema lifetime to the allocator, columns,
dependencies and presentation roots of the same checkpoint. The
current projection transports canonical values. It cannot restore
an entire simulation or perform arbitrary authoring traversal.


**Engine at 2eb275736a.** The Store probe returns K cursor order
from each sealed primary and fallback word. To retain it across
calls, supply a cache owner for each Store column, the actual
world epoch and revision, invalidation on restore and write, and
a source borrowed across repeated traversals. The detached Sample
binding uses a game-written single-column bundle and query. Supply
the live allocator mask, registered writer tag, exclusive page,
shared query stack, spawn break and typed release operations on
the actual World to connect other game bundles. The shared hash
plan selects live memo hits, sealed content, paged requests and
ordinary encoding. Map, Values, Value and ResourceNested have
closed K operations. Publish the binding tag on PagedHash at
registration with the map roots, value view or canonical nested
loan, memo and metering on that slot. An opaque function pointer
does not identify the body. Preserve custom callbacks separately.


**Registry at 2eb275736a.** The current projection and the original
gd_describe wrapper now pass the fixture check. The earlier stale
Math and Data copies were refreshed by the lead. The closed session
uses a gate per registration and world. Its six concrete bodies
have no list and never lend state outside one dispatch. For live
World calls expose the stable maker id, optional list and world
epoch at registration and supply a typed state image and abort
operation for each additional hook. Poison and visible effects
remain with the caller. Core Identity uses the published derive
graph. The provider needs the game-specific manifests, including
Plant, Gesture, Pack, Fighter and their constructors. The bounded
row decoder needs an exact end for each row. A multi-row run has
no such offsets. Please provide a prefix entry taking the actual
reader position and returning the next position without rejecting
a suffix. Custom readers and the final Store installation still
need their registered bodies and ownership transfer.


**Joined check at 31a620780c.** The stock provider gate reports
shared/lerp.lsrk differs from its provider. Game Math has changed
tie handling. A separate byte comparison also finds differences in
shared/fields.lsrk, fields_test.lsrk, sort.lsrk and sort_test.lsrk
relative to Game Data. Please refresh the published copies. The
shared check stops at the resourcewire sweep because its generated
shared/data_codec.lsrk has changed. Please rerun that sweep against
the current codec. Schema uses the published Core projection.

**Data at 31a620780c.** The Camp probe now checks both save forms
against the pinned Parsed reader. For exact-shape loads use
gc_schema_section to locate the appropriate ID in the specified
namespace. Retain the capture for packed sections and a separate
destination per compact section. A sealed claim needs a matching
external digest. The outbox digest is separate. On a parser error gc_schema_section
returns at, why, detail and version from Parsed with its code and
leaves the loan empty. This does not open
a World. Supply a registered typed installer for the decoded Table
and each Pack and Fighter, a shared-value identity owner, allocator
and checkpoint roots and the hash and rollback operations on those
same roots. Keep evolution separate from the exact-wire entry.
The parser still takes a single slice for the original capture.

**Declarations at 9103dc16d5.** The forced outside-read warning
passes with the shared recorder and the debug-only location loan.
Use gc_schema_record with the current bank, op 17 for rows, 16 for
explicit dependencies, 4 for resource access and 6 for before.
Retain the first caller location on a newly appended outside
resource key. Swap that key-to-site data at the same successful
commit as outside and consult the preceding bank before recycling.
The published triples cannot represent a Rust Location. The scratch
driver keeps those pointers in a private side table. For the joined
implementation add a site handle alongside the outside entry,
a borrowed source map and an output for the selected site before
bank rotation. The complete comparison of retained Sim roots and
the paged resource callback are still open.

**Registry at 9103dc16d5.** The new ColumnEntry.kind binding
uses the shared directory, with saved shape handles indexing the
list and no shape on derived columns. K computes the layout from raw
alignment, stride, class, clone and drop facts. The host checks it
against the typed constructor before installation. Supply those
facts at registration time plus an installation interface for
TypeId, clone, drop, encode and decode glue. The only public source
of these today is invoking the typed kind factory. Its existing
allocation layout cannot be bypassed safely when handing a Kind to
Rust Store. The column directory alone cannot create a typed Kind.

The closed Table, Blob and Seen path now consumes resourceinfo and
resourcewire. An exact declared wire and the registered body and ID
are required together. Return the three body codes at registration
for these exact types. The public ResourceEntry has no such tag,
and a name or shape alone cannot identify its Rust implementation.
Supply additional body registrations for custom types, the typed
constructor for each owned or shared field, and a World claim to
retain the decoded root. An evolving Reader still needs the actual
migration plan and current callbacks. The current projection copies
bytes before releasing its temporary pool. The resource slots and
open AnyResource installation remain with World.

The four shared Data copies reported at aa4e82d684 were refreshed.
The generated codec and shapes siblings both define GDReader.
The catalog import uses the lead's data_module on the private
shape internals exactly as in the production join.

**Data after the shared publication.** The alternate Rust entry now
routes all ten aggregate calls from data and both derive_names calls
through the registered graph reader and writer, installing canonical
spans in a detached column before hydration. Declaration refusal alone
selects the earlier K reader (Opt65). The scalar bodies remain separate.
Supply typed constructors and inverse field accessors for derived
Fighter, Stance, Pack, Shared<Table>, owned Vec/String and nested
entities. The original Data API accepts and returns actual T. The
published event writer needs a caller to extract fields and its
reader cannot create those objects. Keep the claim alive through
World rollback and restore, bind the migration Wire to typed callbacks
and supply actual Sim saves and hashes for the Camp scenario. Whole
aggregate encoding still runs in Rust. Re-encoding a decoded span
does not establish the inverse typed entry.

**Declarations after the shared publication.** The added Rust probe
captures the actual before/after values of the Nested edit. K pins a
directory, restores a replacement column, compares graph events on
the retained and edited runs and resolves the declared labels. All
eight column/resource and paged/ordinary cases match the checkpoint
and saved descriptions. The twelve metadata cases now follow nested
About bounds in K. The original authoring and first_difference entry
points still need a directory of actual Sim roots tied to the same
allocator, a ResourceNested paged comparison callback with registered
body identity, and an authoring traversal with unit/default callbacks.
GsCaptureState alone has no resource, hierarchy or saved-file roots.
The resource warning is now exercised by the recorder path above.

**Engine after the shared publication.** The marks adapter now passes
both eight-word windows and the stamp arrays to gc_engine_window.
K chooses sparse or full probes, tracks work, applies restore floors
and merges both sides even when only one side changed. Rust iterates
the result bits, maps live entities and owns the source side tables.
Transport currently copies 64 Cell values per available word even
when K probes fewer. The logical work counters omit this conversion.
A million generated inputs compare all stamps with the sparse result,
presence and work. A separate probe reads initialized bytes from
Sample through gs_loan_open, a K byte slot and gs_fetch_open/find/close.

For engine::get_mut and Marks::pages the public results are Mut<'w,C>
and Pages<'w,C>, including writer exclusion until drop, lazy write
marking and references into the same live table. Supply shared
World-owned version handles and a typed view bridge tying a K hold
to that lifetime and to detachment, release on unwind and writeback.
gs_fetch_collect closes before delivery. A detached byte arena cannot
expose that borrow. Insert/remove also require registered clone and
drop semantics, allocator changes and the actual returned C. The
allocator marks and hierarchy subtree owner remain separate.

**Registry after the shared publication.** The live read_rows overlay
now transports the Kind constructor's clone flag, drop flag, class,
codec, layout and identity to gc_schema_kind. The budget consumes the
installed descriptor. The separate declared-codec check drives
GdsGraph, GdsCursor, GdsWriter and GsDetached through publication of
rows whose complete representation is canonical bytes. The shapes
carry capacities and planned bits. A shape alone still cannot select
that implementation. Holder in oracle/limits.rs advertises u32, rejects
1001 with its own message and turns 7 into 6. Ledger enforces ordered
unique keys. Supply a registered codec identity with a K decoder,
encoder and clone/drop operations for those cases, plus a constructor
for the actual World table. Preserve prefix errors before later rows
and retain the non-wire depth-65 path. gs_stage_install commits spans
into GsColumnValue, while Store::open takes typed allocations.

The session check retains one arena per live or detached world across
the six published factories. It loads bounded sections in registration
order, discards the entire failed candidate, calls Probe before retiring
Dropper and saves by name. One million section permutations include
307536 successes, 307960 short reads and 384504 trailing refusals.
Open Make is a function pointer with an EngineKey and arbitrary returned
dyn Capability. The wire name and TypeId do not identify its constructor,
hook, erased checkpoint or codec. Supply registration-time body ids,
a retained World arena shared by Sim, save and restore, and dispatch
for the other bodies, including arbitrary hooks that read World.
gc_boundary_call has only Probe's tick and two failure flags. The six
closed bodies do not replace the live open registration surface.

In the integrated overlay Resources::hash now feeds every ordinary
cold encoding to gc_engine_resource_chunk in windows. Supply the
complete u64 byte length on the first call, including the presence
byte. Lend six u64 words between calls and publish only the final
digest. The existing typed encoder, counters, cache coherence and
paged callbacks stay with Resources. Keep the World and resource
seams open until those owners move.


The typed scalar path now imports shared/argwire.lsrk with data_codec
from oracle/base/wire_provider.py. The simulation adapter chooses the
registered tag using the concrete Args type, never the serialized data.
It preserves the original evolving reader for all other types. Camp
uses unit Args. Its owned and shared rows still require live typed
Store capture and reinstallation, persistence and hash providers.
The six scalar codecs cannot handle Gauge field evolution, Fighter
enum hydration or Pack sharing. A structural projection and Camp trace
are differential coverage only. Keep those aggregate seams open.

The four game catalogs bind via shared/registration.lsrk. Schema checks
each compiled ID and all three member counts before using descriptors.
Registration and Args shape are fields of Calls in src/sim.rs. There is
no Game::registration invocation in src/registry.rs at this Rust pin.
The closed adapter replaces both projections for Scene, Field, Ordinary
and Example. A general registration still needs game-specific makers,
initializers, paging, hooks and typed shape metadata. The shape wire
bytes omit authoring names. Preserve those separately in Content.

The core membership, pose and matrix columns now use shared/rebuild.lsrk
in the scratch simulation. Selection runs after normal READS validation
and inside the change guard. The Rust Tree still walks roots and owns
the Frame values and typed store. Other ColumnEntry callbacks need their
own bodies and typed result codecs, including arbitrary World edits,
scratch operations and unwinding. The zero cache body alone cannot
preserve the scratch assertion and side effects in scratch_boundaries.rs.

The resource roster now resolves through gc_schema_resource_slot.
A list's local ordinal selects its static reader. The unique declared
ID is the stable kind, including zero and u64::MAX. The shared payload
pool covers closed byte values. For a live slot, pass the World-owned
arenas and root to gc_schema_resource_read with the expected registered
ID and exact destination. A missing, stale or mismatched root refuses
the read without writing. The standalone import test uses the published
payload module and the core join supplies its internal projection once.

What remains for registry.rs is an open ResourceEntry.decode, shape and
about family. Each decoder must accept an evolving Reader, consume just
its own bytes and construct the selected type with that game's clone,
hash and drop behavior. The pool cannot infer these operations from
kind or length. Keep typed reader dispatch open in SEAMS.tsv. The K
byte specialization alone does not replace live Rc<dyn AnyResource>.
For declarations.rs retain the originating file and line alongside a
resource read through deduplication and the warning path.

The World name collision at 74a884c05 was resolved by 06c95271d.
Keep both dense files. The combined build at 513a16a27 passed on
both targets with the Update 5 tools. The supplied ID adapter uses
the existing schema selector. No change to shared types is needed.

The typed gameplay surface remains open. K hooks are indices, so a
closed game needs a generated dispatch owner for maker, boundary, kind,
decode and rebuild calls. Current integration still invokes the real
Rust callbacks through the scratch adapter. For engine marks, supply both sets of stamps and presence masks.
K now computes effective presence before the live identity check.

## Activity and typed access

Provide a separate twelve-word u64 state for each activity walk.
Request 1 consumes column marks, including removals. Report dead
indices with event 1 and live ones with event 2, then end with event
3. Request 2 takes a resource answer (3 absent, 4 marked). Request 3
publishes the row count and up to eight live entities, then takes
event 5. Zero completes the walk. Changed pages use a separate
three-word u32 pending run, sorted effective indices and one final
drain. A full page range ends at row 64 or 512, exclusive.

The reads recorder currently stores the resource slot for op 4.
The ignored declarations warning needs the original authored file
and line to travel with an outside observation. Preserve that site
alongside the first observation through presentation and warning
selection. The existing dependency key may still be deduplicated.

### Coverage ownership after the independent audit

The lead removed the generated duplicate rows in 9caac8d8e. Keep the
six authoritative claims here. Generate the aggregate in scratch with
`python3 oracle/ledger.py --groups` from core.
