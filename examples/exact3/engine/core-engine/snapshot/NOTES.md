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
3214567e refuses --target with --owner. Wasm is unchanged. At 03cc742837 the 232-file production
join built in scratch with the owner flag. The generated combined.rs and
libcombined.a passed the same 13 native vector replays as the separate
snapshot archives.

The 488-line builder now uses the same CeSnapshotMount session for
CeDevBuilder and CeEvalState. All seven evaluation sites lend their
current lexical leaf to ce_eval_scope. This covers arguments, initializers,
region subjects, row keys, mode pins, ordinary bindings and list subjects.
The generated adapter and stock snapshots disagreed under an omitted
binding or a substituted Value::Unit. These tests exercise evaluation.
They cannot yet establish ownership of property conversion.

CeDevBuilder owns the operation sequence
and CeDevSlotLink owns the lexical caller. The shared operation payload
is a u32. It still needs the actual StyleOp arena and StyleTree apply
and query operations. exact-plan-kernel-helpers must supply prop_value,
icon_source, atom_face_paint, pinned, theme_table_at, set_binding_style
and KeyframesTable.resolve with ordered errors. exact-kernel-style must
supply StyleProps and the tuple-scoped theme recorder, including missing
token reads. The published CLI KsTreeBatch updates graph columns and action
destinations. It leaves the typed patches with the caller. KsThemeBinding
restores a table but does not report token reads. The snapshot needs
ks_style_tree_node with a borrowed computed node, ks_style_theme_recorded
with ordered names, and the conversion providers above. Keep builder.rs
partial.

The 1,353-line mod.rs uses shared/evaluation.lsrk and
shared/scope_cache.lsrk directly in mount.lsrk. Both constructors
install CeEvalState. Its slots, resources, tail cells, mutations,
root handles, nested jobs and read log are in K. The plan retains a
separate K cache for constants. Each execution lends just the requested
plan and root cells to ce_derive_choose alongside its own K extra table.
ce_eval_begin selects the indexed, foreign or speculative path.
ce_eval_complete chooses fallback, return or propagation. The five
published seams need no field changes.

Keep mod.rs partial. The remaining calls need exact-core-eval run and
Scope with a borrowed CeDevScope, the original trap including pc,
and a typed Value result. core-eval/shared/eval.lsrk now offers
ce_eval_resume on projected bytes. It needs a plan and value wire bridge
and a handler for the Scope request and reply protocol, including live
route metadata and trap conversion. The core-eval trial changes the
visibility of private core-route fields in scratch. The engine join
still needs a provider for these loans. A K plan provider must retain Code and Value
handles, including String, Option, Record and List projections, shared
constants and release. Resource failure records still need conversion
to the three typed fields. The live session and route launcher still
supply committed inputs. The tree needs apply, roots, node and property
loans, and release. Without these, the adapter must retain Rust payloads
and issue evaluator callbacks.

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
