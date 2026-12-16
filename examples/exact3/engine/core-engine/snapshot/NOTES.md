## For the lead

The 1,353-line mod.rs now uses CeSnapshotMount in mount.lsrk. It imports
shared/frames, shared/views and shared/projection_store and takes the
four image and collection records from types.lsrk. For the generated
native Rust interface select --owner CeSnapshotMount on the scratch join.
The ordinary engine join resolves the same imports through join.list.

For the combined adapter, oracle/adapter/groups.py already rewrites
snapshot_abi::mount::host to ce_bindings::host. The ordinary combined
archive does not emit host. In oracle/check.py keep --target=native64
for verify. For the combined native build only, when the source contains
owner CeSnapshotMount, pass --lean --owner CeSnapshotMount in place of
--lean --target=native64. Keep --release, --emit-abi and --static-lib.
3214567e refuses --target with --owner. Wasm is unchanged. The 184-file production
join built in scratch with the owner flag. The generated combined.rs and
libcombined.a passed the same ten native vector replays as the separate
snapshot archives.

For the 488-line builder, CeDevBuilder now owns the operation sequence
and CeDevSlotLink owns the lexical caller. The shared operation payload
is a u32. It still needs the actual StyleOp arena and StyleTree apply
and query operations. exact-plan-kernel-helpers must supply prop_value,
icon_source, atom_face_paint, pinned, theme_table_at, set_binding_style
and KeyframesTable.resolve with ordered errors. exact-kernel-style must
supply StyleProps and the tuple-scoped theme recorder, including missing
token reads. Without those providers the bridge still evaluates and
converts bindings and drives the recursive walk. The omitted conversion
control cannot establish K ownership yet. Keep builder.rs partial.

The shared tables hold u32 references. They do not provide a retained
exact-plan Value and Code store, including typed row keys and argument
code, or an EvalState with resource tails and exact-core-eval Scope/run
returning the original trap and reads. The image's tree and roots need
exact-kernel-style StyleTree apply, roots, node lookup, properties and
release. Those Rust objects still back the adapter. K owns the links,
bindings, view allocation, tuples, token spans, collections, region set,
journal order, pair lookup and publication. Rust materializes borrowed
results on demand. The live reader still supplies committed slots, route
launch and scene properties. Keep mod.rs partial at rung 2.

The parent ledger now omits all five style_snapshot rows. This directory
owns their 2,639 lines. No shared declaration changes requested.
The step construction scratch directory now needs six zeroed u32 words
per program. The cursor still returns dense handles. The adapter size
and replay allocations have changed together.

## Integration

Use join.list with the common engine prerequisites. The lead supplies
base_validate with the same UTF-8 implementation as the one
selected from base 006 in this group's standalone check. support/ selects
the JSON quote, value defaults, plan columns, viewport and evaluator
wire declarations that full upstream files would otherwise duplicate.
check.sh regenerates those fragments in memory and rejects any
difference. Evaluation symbols have a snapshot prefix because ce_lower
is already the paint group's stacking search. The probes under repro/
are dependency diagnostics and are excluded from join.list.

The base refresh and Python 3.9 zip issue in LEAD-NOTES are addressed.
The group check compares complete vendor files before the join. Mutation
copies use the committed support files and the supplied CE_TYPES path.

The pinned core-link fixture fails to supply Links.clipboard. Keep the
nonzero exit of the full engine command and the stock control. See
evidence.json for the actual commands and results.
