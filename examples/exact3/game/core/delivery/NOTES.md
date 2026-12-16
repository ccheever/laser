# Joining delivery

Start with base/join, including GDSip, text and types exactly once.
The manifest here excludes tests, harness code and the base.
History owns the lifetime check, tick policy and fork fault switches.
Saves retains pending streams separately from the emitted digest.

## For the lead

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
seam. The delivery-audit example instruments 11 additional owner calls
via the resolved integrated directory. The public records GcTick,
GcEntity, GcSpan, GcMessage, GcCueKey and GcCue come from types.lsrk
via oracle/imports.py. No layout change is needed.

Please keep outbox::typed decode open. Delivery needs game/data and
game/derive to provide a way to call user-defined Data decoders
and build the caller's concrete result type, including recovery from
a rejected field. A registration with only scalar Args cannot cover
custom decoders. Until then use gc_message_read and gc_cue_read for
individual fields. The host retains generic dispatch and construction.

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
