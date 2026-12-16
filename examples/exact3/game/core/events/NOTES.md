# Integration

Append the files in join after the core prelude. Input wire tags use
the released order in types.lsrk. Keep the two-contact option explicit.

## For the lead

No changes requested to types.lsrk.

The integrated join now uses the GDReader, codec and shape definitions
provided once by base/data.join before events. Local
standalone builds use event vendor copies. Only append commands.lsrk
for development. Select GC_DEVELOPMENT_DELIVERY=false in that build.
No other configuration requires editing the input wire format.

The aggregate at 9a723f226 with this Events join built on 2f0700f0.
All 140 sources passed both targets with 4,870 approved sites and
4,092 residual checks per target. The development
ABI test library is separate from the production manifest. InputFault
uses a one-based u32 in GcInput.fault with zero for normal execution.

For queue and history, gc_events_insertion returns the insertion
index in the low word and the argument rank in the high word.
gc_input_admit needs detached candidate storage and the count of
decoded arguments. Only a zero status commits length and arguments.
The frame layout and the remaining mutable Rust Vec loans
are described in README.md.

### Typed input storage that other groups read (2026-12-16)

Input's pending rows stay Rust Vecs of InputEvent, Press and Held
because other groups' code reads them as those types: saves and
migration call `Pending::read` and `validate`, history clones and
assigns `Input.pending`, `moves` and `anchors`, tools takes
`Pending::shape()` and `queued()` borrows, and queue sets
`Input.volatile`. Each row carries a name or payload, which no K
record can hold (BLOCKERS.md, repro/typed_rows.lsrk). Moving them into
K needs those callers to take K-owned rows or frames instead; nothing
here waits on a shared type. Contact anchors carry no text and move
into K rows without a caller change.
