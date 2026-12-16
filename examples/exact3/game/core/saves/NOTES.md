# Save interfaces

Use the lead's base compression and digest, delivery's GDReader, codec and
shape, and events' pending input validation once in the joined library.
History supplies the Data wire helpers and owns sealed captures. The saves manifest excludes these prerequisites.

## For the lead

For src/save.rs the segmented reader now uses GcSectionCursor for
every wide length-prefixed body. Two trailing loans cover the full
u32 body and four-byte prefix. The writer emits column bodies through
the same provider. Full wide writes still need a segmented shape and
entry builder, compact output sink and an allocator writer that does
not concatenate all sections before emission. Wide entry metadata
and Pending validation still use the host reader.

The borrowed GcPendingRow prefix now points into the same validated
queue for argument ranks and ticks. Please expose the private Pending
event batch and its argument replacement and typed install operations
so one directory survives edits, held move admission and restore. The
private Vec and gameplay payloads still have no shareable owner.

GcFactoryKey binds a slot and list for transporting a checked word
or empty image. The Rust registration exposes only list, opaque Make
and optional Boundary. Please attach a trusted body id to that tuple,
supply a live world generation for the entire gate table, and expose
an unwind-safe loan on the actual capability. Matching a name never
authorizes construction or a downcast. The game still owns its effects.

GcLoadContent consumes the parsed directory, original source and
pending triples for the supplied Blob and retains the private table
through publication. Please expose the typed session install and
error projection, registered resolver id and computed maker parameters.
Neither a constant fill nor a custom resolver can be recovered from
the Rust closure. Game callbacks still construct the objects and
supply typed failures. A computed maker must use the sealed setup.

For src/save/migration.rs and src/save.rs GcMigrations now owns
declaration order, ranges and failed registrations. GcPrepare drives
current, setup and queued scalar arguments on closed paths. The
published widening, filtering and Fields operations have differential
or direct tests. Rust Migration exposes source, destination, schemas
and is_typed, with the actual operation hidden in Rc<Apply>. Please
bind a trusted operation id at construction. The same shapes permit
arbitrary closures with different refusal or value behavior. Supply
a callable for open bodies, lazy typed defaults, compound plans and
typed column and resource replacement. The Pending provider also needs
argument replacement in its detached event batch before installation.
Resource shape and about are closed to Table, Seen and Blob.

The December 16 providers are in the save join. For src/save.rs the
directory owns the section layout, content indices and compact reads.
Frozen images in save/frozen.rs still require Entry and Cow slices, and
ContentOps.Load borrows the Entry slice. Please provide constructors
taking a pinned directory and independent section loans. Wide metadata still needs a segmented entry reader.

ColumnKind now supplies the scalar journal's layout. Store installation
still needs the full list of native stride, alignment, drop and type keys
alongside the registered constructor. ColumnEntry currently exposes that
through the opaque kind function. The three closed resource bodies use
the registration, never a saved shape to pick a codec. Supply concrete
construction and disposal for arbitrary game types, and a reliable
registration key for custom decoders that reuse a published name.

The supplied Blob can now be checked against its source after the
budget and resolver gates. The private ContentOps.Load returns an
installation closure. Please publish a sealed slot and claim at that
boundary, keep its original revision through commit, expose the setup
argument key and constant-fill value for computed Blob registrations,
and let the writer borrow the digest directly. The registered Make
closure cannot be inspected to recover a fill byte. The shared maker
handles this closed case directly in the oracle. Live simulation
content still needs that registration, including game resolvers.
Input keeps logical contact fields private. The save path lends the
encoded lists to K, which owns their directory and canonical output.
Please expose the live primary and held prefixes and a typed install
operation for Pending and Anchors.

For src/save/adopt.rs GcAdoptSlot takes a GcSim with the actual clock
and identity and a one-based loan to the detached Rust simulation.
K retains the six-word records and five-word fields and transfers
one ticket. Please publish a loader returning owned GcCapture roots
for World, Pending, Content and the lifetime, with typed release and
installation. Sim::load_reported_with still returns a Rust Sim with
an Rc lifetime. The ticket is local to one invocation.

Listing and Describe and their original fixtures now run in the join.
Sim::describe and the saved header supply sim::types::Description,
with ordered Shape pairs, content ids, arguments, input_shapes,
chance and tick rate. Neither provides authoring::Description or
Authored metadata. Expose a registration snapshot mapping each type
to a declared shape, interned node, role, path, probe, look keys,
defaults, units, hints and ordered assets. Preserve separate saved
and candidate banks and supply the canonical wire projection. A
record id cannot select a probe. Including tool metadata in equality
would change which saves continue.

In src/save/adopt.rs DecodeError and flat Fragment arguments now use
shared diagnostics. The public Rust AdoptRefusal stores only the reason
and identity flags. Its input has no site or scope field, so the adapter
retains the inspect or load site and passes an empty path. Please expose
a typed content failure with the original site, path and immutable notes
for nested receipts. The private development sentence still requires
Rust Display. The provider does not supply a const-callable label for
AdoptOutcome::as_str. The existing E0015 reproduction still applies.

In src/save.rs the six closed bodies use shared capability, capwire and
boundary. Please expose the published factory key on each Rust
registration. A name cannot authorize an
Any downcast. The adapter still calls the game's save and load for
private state and invokes the real hook to deliver the observed tick
and preserve its private log, write guard and unwind effects. Open games
also need a typed failure result and cleanup on an interrupted callback.

The Store journal now owns initialized scalar row bytes, staged values
and private page versions. Please expose the allocator's live entity and
generation checks, one typed install into the pending World and a
retire operation for compound values with destructors. The adapter
still receives canonical bytes from Column and hands the committed
bytes to decode_column. An invalid or custom codec needs that typed
reader's original diagnostic. No native page enters K.

For Data the graph supplies flat record plans and typed scalar resource
events. Please expose a typed construction and release binding per
registered field including custom decoders, lazy defaults, and a way to
transfer ownership of compound resources and attach their failure site.
The existing callbacks materialize Rust objects on the far side of the
wire. The shared graph alone cannot build those objects.

For save/migration.rs the active shape now comes from the matching
closed registration. Keep the saved shape, step sequence and registered
game defaults separate. A complete migration still needs K storage of
the typed migration definitions, dispatch of each registered transform,
a typed column rewrite sink and lazy default evaluation. The graph
now decides flat evolution and converts flat integer and boolean values
including tag permutations and retirements. The typed callback still
owns a missing default, custom or compound representation and errors
from a game step. Please supply the typed step and default dispatch
with per-row failure ownership so these paths can commit together.

The new save.rs consumer imports registration, rebuild, pending and
argwire. The following pieces still require provider changes.

- Registration needs an open typed registry with the full list and
  member descriptors, capabilities, content hooks, defaults and a
  callable game identity. A list summary and four fixed shapes suffice
  for matching the published wire layouts. They cannot construct an
  arbitrary Schema. The adapter still asks the active game for its type
  and list definitions. It never selects that type from saved bytes.
- Membership gets an immutable Links pass and commits the live
  gc_rebuild_get cells. WorldPose and WorldMatrix need Tree to lend
  a checked walk in traversal order with optional pose and matrix
  frames, fault handling and a way to resolve each frame index back to
  the typed columns in the same epoch. The Rust walk and frames are
  private. User columns need their own typed sinks, including clear
  and failure behavior. A fallback Transform must stay query-only.
- Pending directories can borrow the immutable queue and held batches
  through a save or load. Pending's held players, presses, contacts and
  private queue still need an owner with a direct typed install and
  batch lifetime contract across ticks. The adapter currently converts
  those parts with Data and materializes Pending after staging.
- Scalar callbacks cover (), bool, u32, u64, f32 and f64 when the game
  type is known. A custom Data implementation can declare a primitive
  shape and normalize the value. Such games require registered K codecs
  selected by concrete type, including evolution. Calls supplied already
  erased need that key too.


The [argument](../shared/arguments.lsrk) and [payload](../shared/payload.lsrk)
providers are in use for save.rs. The standalone driver imports their
published records and functions. The combined build takes the lead's
internal projection of each provider once.

- Please extend the argument interface for values that cannot fit a
  u64. A game needs a type key and a stable claim for an owned variable
  length value, plus a registered K decoder, evolution and canonical
  encoder and pause extraction for that type. Pending needs to expose
  the ordered argument events and accept replacement bytes on migration.
  Sim needs to adopt the current, setup and queued candidate together.
- A resource slot needs a mapping from its registered type to a K codec,
  including its Wire evolution, clone, hash and release operations and
  an install operation on the detached World. Ordinary byte claims can
  be staged today. The live slot, game-specific decoding and sealed
  content source still belong to Rust. The Rust slot only exposes
  is_present and encode to save.rs, so the adapter must use that
  encoder to obtain the value. No Rust pointers are used as K payloads.

The base/data.join change supplies all requested definitions. Archives owns gc_compact_save and gc_assemble_autosave.

The adapter uses gc_saves_catalog for parsing and inspection. The
standalone gc_saves_parse and gc_saves_inspect remain in the comparison. On code 0,
three u32 offsets per entry select the header, end of header and body
length prefix in the original save. Rows are columns then resources then
capabilities. Code 12 requests additional triples and 13 needs more
shape scratch. Catalog code 14 requests more directory space.
Discard all scratch after an error. Arguments and event
spans point to a length prefix. The writer contracts are in write.lsrk.

Migration report accumulation uses game/data/migration.lsrk verbatim.
Tree supplies index_types.lsrk and vendor/game/data/index.lsrk before
saves. The standalone join includes exactly those two Tree paths. This
group supplies the two migration record declarations from game/data and
no duplicate GDTree. Move that projection into the shared data join if
a second provider needs it.

History now supplies vendor/game/data/wire.lsrk in its manifest.
The isolated join uses the same path for decoder text. Please retain
that provider before saves, or move those helpers into base if the
History manifest changes. The aggregate needs one definition only.

For typed load, the missing piece is a closed game mapping from a
registered slot to the detached World resource codec and provider.
gc_sim_new_with takes a sealed capture. gc_sim_rebuild_derived enters
the phase but the game still needs to perform the actual rebuild.
Similarly, each typed migration index needs a game-specific transform
and registered schema defaults. Adoption uses one candidate slot and
indices into the two description loans. No new frozen layout is needed.

The seven rows use the brief's newline convention. The aggregate
join includes History's wire helpers once. Migrated resource entries use
Tree's existing gd_sort. No additional Data definition is needed.

An entire save may exceed one u32 slice even when each section fits.
K reads its bounded header and segmented length-prefixed bodies. The
remaining wide entry and write requirements are listed above.

## Update 6

The existing group join still supplies the shared Data shape encoder
and Tree order helper once. The new name, initialiser, migrated part
and declaration rows are public numeric records defined once in their
respective modules. Each is local to one production file and its
generated ABI. No shared type was duplicated. The lead’s shared manifest now supplies arguments and payloads.

For the lead, the remaining provider needs are typed World and resource
codecs, registrations carrying the game's typed transforms and default
values, and column rewrite and recursive shape conversion. A concrete
named function is now accepted when selected in its own K module.
Open game registrations can supply operations after Core has been
compiled. The reduced field and operation examples are in the lane
blocker report. A const Rust caller of AdoptOutcome::as_str also needs
a const-capable label binding.
