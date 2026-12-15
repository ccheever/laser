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
The web join script accepted embed + facts + windows. At the same merge,
assembling all eleven landed groups stopped on conflicting json.lsrk
vendors, including records/vendor/op/json.lsrk and records/vendor/base/json.lsrk.
This also occurs with windows excluded. Please disambiguate those modules
when integrating. Reproduce with oracle.join.assemble in GROUPS.tsv order
and a fresh scratch destination.

The fact consumer needs ordered nodes_at and regions_at for (parent,
arm), slot owners, guard subjects, baked membership and constant or
finite choices for each binding code and scope. The producer needs a
plan-owned cache for the window and drag rows. See pitch.lsrk, lazy.lsrk,
height_drag.lsrk and grouped.lsrk for the current wire layouts.
