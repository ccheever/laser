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
