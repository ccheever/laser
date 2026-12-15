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
