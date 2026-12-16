# Joining delivery

Start with base/join, including GDSip, text and types exactly once.
The manifest here excludes tests, harness code and the base.
History owns the lifetime check, tick policy and fork fault switches.
Saves retains pending streams separately from the emitted digest.

## For the lead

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
typed decoder and derive paths described below still need callers'
constructors, recoverable reads and alternate wire plans. The
generated native owner binding also refuses a single slice longer
than i32::MAX. Extending the underlying transfer to wider streams
needs a segmented owner read and capture or a wider binding.

### Published Data provider at aa4e82d684

[registered.lsrk](registered.lsrk) imports the original
[records](../shared/records.lsrk), [shapes](../shared/shapes.lsrk)
and [values](../shared/values.lsrk). It uses gds_shape_decode,
gds_read_begin, gds_read_next, gds_read_fail and the typed writer
for the canonical Message, CueKey and Cue codecs. The scalar and
String cases of Message::value and Cue::value now consume one
complete graph value. The small registered entry is built separately
from the flat join. The overlay links libdelivery_data.a and uses
sibling hard links to the published files in scratch. Keep the
shared join in Core unchanged. The overlay also opts only these three
types into DeliveryData in the scratch derive crate. It keeps the
original metadata and alternate schema and codec fault paths.

Please keep game/core/src/outbox.rs partial and outbox::typed decode
open. Two properties of the open Data contract are missing from the
graph API. A decoder can choose fields dynamically without providing
a working shape. It can also catch a failed read and continue from
the resulting cursor, including inside a length-delimited child.
GdsCursor needs a registered shape and its first error is terminal.
gds_read_fail records a failure and cannot resume a custom reader.
See Custom in oracle/adapter/probe.rs for a concrete example. A
complete binding needs a caller-provided decode operation over a
recoverable reader and a typed result or constructor for the
caller's T. Do not add a shape preflight or a 'static bound to value.
Keep the existing Reader hooks for these callers. Game Data and
derive still need a shared mapping for evolved record field plans
and their callbacks before the scratch alternate path can go away.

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
