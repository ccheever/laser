## For the lead

The joined verification includes shared/*.lsrk. The runtime assembly
in oracle/assemble.py integrated() currently adds only shared/flow.lsrk.
Please include the same shared modules in both assemblies so the paint
adapter can link the group, piece and placement arenas in the runtime
build. Keep the frozen records unchanged.

Keep session.lsrk in native.txt. The current internal join uses
shared/{flow,prepared_refs,paint_state,shape_wait,placements}.lsrk.
TePaintSession takes an append-only job index and one core loan.
The caller lends four separate empty placement arenas, one per tag,
and allocates increasing shape tickets for each job. Keep them private
until te_paint_publish. On cancellation discard all four and release
the loan. On success retain it through reader release. A release
result of 2 grants the final core disposal. The layout owner must
reserve the retirement queue entry before releasing that holder.

For a portable runtime please expose the owner of the prepared,
shaping and layout payloads through a generation-checked handle.
The runtime needs read access to source columns, levels, selected
run spans and edge data, and an acknowledgement on transfer into the
layout retirement queue. Include the layout length resolver and
its exact authored percentage and calc inputs in both joins. The
frozen primitive records suffice for the group algorithms. The
current group and piece indexes use caller slices because the arena
maps cannot be passed to exported Wasm steps.

The lead's oracle/groups.py inventory reports
`AssertionError: .../rust/text/engine/src/bidi.rs` at line 40.
The three bidi rows have 1014, 171 and 697 physical lines. The lead
counts the terminal empty lines too and expects 1015, 172 and 698.
The six paint rows match that convention. Please reconcile bidi's
counts or standardize the convention across the engine. Running
`./check.sh joined` uses the group order independently of inventory.

## For the lead

The private paint owner now uses the shared core loan for its candidate
projection. Please publish the actual PreparedCore slot and a session
shared by all borrowers, including a final release hook. TeCoreLease
does not contain the core or provider payload. Paint needs the prepared
column and level tables as loans from that same owner. TeCellColumn
starts at byte 0, so a suffix currently has to rebase its bytes. A
window origin and access to the frozen optional columns would avoid
reprojecting every candidate. Please expose prepared discretionary rows
once per paragraph and cell-key lookup in addition to end-key lookup.
TeShapeWait also needs the shaper's typed completion and failure payloads.
TePlacement stores only an ID, so published Line buffers still need a
payload owner and a transfer operation to the layout queue.

For cached runs, expose a constructor for a requested IsolatedShape
(target, selection and Edges) without calling CachedRun::line_source
again. IsolatedShape::new is private to shaping.rs. A prepared run
table loan would let the binary search start directly on shared rows.

The shared group map now supplies box offsets. Please expose a slice
of the prepared box payloads (fonts, edge values and style links) and
a typed layout resolver for Calc and authored percentages. TeBoxRange
only links the payload ID. Numeric TePaintExtent retains the fields the
unchanged walker reads. TeExtent has only above_bits and below_bits.

Pieces uses a TePieceKey arena per descendant set and another for member
IDs. Please publish a retirement API accepting the owned piece, fragment
and run row blocks with acknowledgement from FragmentArena. The current
queue takes Rust lists and cannot take a K session or a list of arenas.
