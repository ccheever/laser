# Joining delivery

Start with base/join, including GDSip, text and types exactly once.
The manifest here excludes tests, harness code and the base.
History owns the lifetime check, tick policy and fork fault switches.
Saves retains pending streams separately from the emitted digest.

## For the lead

### Data derive and recoverable payloads at 2eb275736a

Keep game/core/src/outbox.rs partial. Both published seams now have
concrete users. [registered.lsrk](registered.lsrk) registers Message,
CueKey and Cue with gdr_core_register and supplies their full named
shapes and canonical skip, read and write operations. CueKey uses
staged events and gdr_encode. The two records with unbounded vectors
stream through the same registered graph. [payload.lsrk](payload.lsrk)
imports gc_outread_custom and GcCustomPayload for the top-level
Custom caller of Message::value and Cue::value. This path needs no
shape, encoder or static lifetime for T. Core's payloadread_fixture.py
can still extract the original Rust decoder unchanged.

Keep both roots outside the flat join. The overlay links
libdelivery_data.a and libdelivery_payload.a. Their generated bindings
share registered/abi/delivery.rs. A single import graph fails because
gdr_codec and data_codec define different GDReader layouts. The
separate builds use the original published modules directly.

What remains for the lead and game owners follows.

* Provide each other caller's named K operation, result and conversion
  to T, including any effects or rollback. A concrete top-level Custom
  finishes both readers. It cannot stand in for a nested decoder that
  must leave a suffix for its caller. Open Data implementations can
  recover and choose their next field at runtime. Keep the generic
  Reader hooks until those operations exist.
* Connect Game Data's saved Reader field plans to old and current
  declarations, skips, defaults, caller checks and fault injection.
  gdr_evolve takes two handles and a complete input. A Reader may
  have only the saved slot plan for a nested prefix. It must keep the
  original saved field order, seek position and error behavior. Static
  About and slot callbacks still come from the derive.
* Public lifetime Rc and enum projection remain Rust. CueKind::named
  still needs the const FNV declaration path. A single native owner
  transfer above i32::MAX still needs a wider or segmented binding.

### Joined allocation bound at 2eb275736a

The 383-source joined overlay failed the content header test at
mutation 56 with 129 allocations. The preceding Delivery overlay
on the same join failed identically. The host now reuses at most
one empty session block per thread after the generated restart
releases all arenas. The unchanged test passed all 10,000 mutations
with a maximum of 128. Keep the generated restart, fresh identity,
create, start and mail_start together. Simultaneous forks still have
distinct allocations. There is no remaining allocation margin.

### Detached messages and cues at 9103dc16d5

Delivery uses the published [mail](../shared/mail.lsrk) provider for
all detached transfers. Keep GcPending private and detached.lsrk
outside the flat join. The existing combined join includes mail once.
The scratch overlay links libpending.a. Its owner builder places the
separate field and method sets of GcPending and GcDetached in one
allocation. A second native session exceeded the joined save loader's
128-allocation limit. The native builder uses the lead's internal
projection because it only accepts declaration siblings. Portable
tests import mail, mail_ops and data_shape directly. libdetached.a
is only used in the standalone grammar differential.

History can use the same private Outbox for take, discard, clone and
comparison. Each fork gets a distinct image identity. Restoring on
the same Outbox retains the image identity and replaces the live
numbering cache. Saves and autosaves can call checkpoint() to get
both canonical lists and their digest from one loan. open() admits
both lists before replacing any live rows. Never retain a row offset
after the read. gc_mail_capture and reader return own the lifetime
of these rows. The Rust buffers exchange data between the two private
sets of arenas and expose the public return types.

No new storage API is needed. Keep src/outbox.rs partial. The open
typed decoder and derive paths described above still need callers'
constructors and alternate wire plans. The
generated native owner binding also refuses a single slice longer
than i32::MAX. Extending the underlying transfer to wider streams
needs a segmented owner read and capture or a wider binding.

### Pending storage

On compiler 3214567e the native backing for Outbox lives in
[GcPending](pending.lsrk). The scratch overlay builds libpending.a
and its generated session binding beside the group or joined library.
Keep this private owner outside the flat join. The separate helper
names are local to this entry. Core's shared/pending.lsrk is the input
queue. Its state and payloads are separate from emitted messages.

For the Message / Cue backing entry in SEAMS.tsv, the Delivery
adapter now supplies the storage for its Outbox clients. Simulation
and Saves read digest() from that session and transfer only detached
images. Verify downstream owners separately before closing the shared
seam. The delivery-audit example instruments the live and detached owner calls
via the resolved integrated directory. The public records GcTick,
GcEntity, GcSpan, GcMessage, GcCueKey and GcCue come from types.lsrk
via oracle/imports.py. No layout change is needed.

The combined prelude still uses base/data.join. Delivery keeps
reader.lsrk and the refreshed codec and shape files in the standalone
manifest. Append the GDSeq projection and fixed.lsrk once, as before.
The new gc_delivery_loan calls gc_section_capacity from the base.
No change to types.lsrk is requested.

Typed value calls take caps after payload, as LE32 words in declaration
preorder for each Str or Seq, including u32::MAX for uncapped fields.
An empty slice selects wire defaults. The schema loan uses eight u64
words per node. Its parent links now support deep typed values. Use
gc_delivery_row only with admitted records and offsets.

## Second audit handoff

The aggregate ledger now leaves the six rows to Delivery. R6 is
resolved. The combined join must include cursor.lsrk after the shared
codec. Calling oracle/adapter/overlay.py also installs the opt-in
Reader transport in the scratch data crate. The merged lead script
oracle/adapter/delivery.sh invokes probe.py after its suites and
counts the same per-case lines. Private operations are exposed only
in that temporary example build.

The lead and Delivery LZ adapters now match byte for byte. Keep
loan.lsrk in Delivery as requested in the f871cbfb9 lead note.
## Update 7 ledger

At 30403ca50e the lead's ledger.py --groups --newlines succeeds
with all 166 paths. The former Schema pin issue is resolved.

## Historical aggregate during Update 4

At 3b5476346 the lead's oracle/ledger.py --groups --newlines
accepts Delivery's 9d7587d8 receipt and stops at Schema's 2f0700f0
receipt. During the transition please include 2f0700f0 among the
previous compiler pins allowed in --groups, or rerun once the
other receipts have advanced. Keep strict combined mode unchanged.
The raw ledgers contain 166 distinct paths, including the six
Delivery rows exactly once.
