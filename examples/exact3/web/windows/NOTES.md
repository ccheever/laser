## For the lead

WebWindow.pitch and .port can index u64 bit tables (zero port means
absent). For viewport and bindings consumers, please add
`item_only_key: u32`, `patch_items: u32`, `fragment_children: u32`,
`margin: u32` to WebWindow. Map first_row to start and last_row to end.
For runtime selection add u32 fields proven, estimated, unpinned,
measured_reach, measured_end, start, end, scroll, patch_items, literal_items,
fragment_children, edge_margin, margin, no_edge_margin, page_items_indexed,
no_recycle to WebWindowSelection. A page option encodes absent, false,
true as 0, 1, 2. Until then the windows group carries these in bitsets
and separate margin payloads.

The group imports both shared records directly. The motion types copy
is a joined dependency, distinct from the unchanged sibling types.lsrk.
The join of embed + facts + windows checked with four modules at
74a884c05. With expressions present the join needs the private closure
in expressions/oracle/join.py. The unresolved names are
plan_bytecode_js_binary_operator, plan_bytecode_js_number_literal,
plan_bytecode_stdlib_returns_option and stdlib_parse_number.
The full join and the same join without windows both report
`records/linked/private.lsrk: duplicate dg_boundary also defined in records/vendor/diag/record.lsrk`.
Reproduce using oracle.join.assemble in GROUPS.tsv order with a fresh
scratch destination. The earlier duplicate json.lsrk import is resolved.

Windows uses web_plan_children_index and web_plan_children from facts
and plan_code_decode in the same compilation unit. It needs a borrowed
slot and guard view, constant and finite alternatives for each binding
code and scope, and a plan-owned cache for the window and drag rows.
See index.lsrk, pitch.lsrk, lazy.lsrk, height_drag.lsrk and grouped.lsrk
for current wire layouts. Each invocation currently gets one immutable
plan generation with u32::MAX as the absent raw plan index in index.lsrk.
