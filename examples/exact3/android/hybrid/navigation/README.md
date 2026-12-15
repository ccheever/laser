# Navigation entries

The lead owns this group. The public mappings are in the parent README.
All K names below have the prefix `ah_entries_delta_`. Snapshot owners
lend rows and column rectangles for the duration of a call. K alone
decides about presentation, selection, visibility and incoming rows.
The encoder owns the temporary frame and commits the returned prefix.

| Rust | K | Storage |
|---|---|---|
| ENTRIES_TAIL_MAGIC | AH_ENTRIES_TAIL_MAGIC | Immutable |
| EntryDeltaRow | AhEntryDeltaRow | One local record per unpacked row |
| EntryDeltaRow::is_placeholder | is_placeholder | Visit bit from route |
| extract_entries_with | extract_entries_with | Settled scene rows, columns, selected orders and captured top into an output loan |
| mark_back_incoming | mark_back_incoming | Mutable rows, stack scratch, covered roots before and after the pop |
| encode_entries_tail | encode_entries_tail | Row loan into a byte loan |
| decode_entries_tail | decode_entries_tail | Bytes into an unpublished row loan |
| predictive_back_enabled | predictive_back_enabled | Read-only row loan |
| columns_disjoint_for_occlusion | columns_disjoint_for_occlusion | Two optional rows |

The ABI uses five u64 words per row. These carry visit, node/outlet,
raw x/width bits, order/group, and column/presentation/flags. In each
pair the first item is the low half. The final word stores low bytes
in wire order. The placeholder bit is derived from the visit whenever
needed and is absent from stored flags. There is no retained slice.
