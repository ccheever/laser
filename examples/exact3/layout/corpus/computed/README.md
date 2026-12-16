# Computed styles and browser observations

Run `./check.sh` with the Exact3 reference in RUST_TREE and the pinned
tool environment. The corpus crate is a binary. Both modules compile
only in tests. See coverage.csv for what is implemented at this revision.
The following is the interface for this group.

| Rust item | K entry | Owner |
|---|---|---|
| computed::ROWS and Read | lc_computed_names, lc_read_columns, lc_computed_engine | K selects the property, style bank and formatter. The layout provider lends typed fields. Repeated names keep independent row IDs. |
| names | lc_computed_count, lc_computed_names | K owns the ordered names including four companion styles. The ABI caller retains returned strings. |
| engine | lc_computed_engine | K writes computed text from typed field payloads, with scratch for nested grid sizes. |
| browser | lc_computed_browser, lc_computed_border_index | K normalizes a row using browser bytes and its optional companion. |
| agree | lc_computed_agree | K scans UTF-8 words and compares numbers and units without retaining the loan. |
| percentage_failures | lc_computed_percentage_failures | K checks exact storage and spelling. Test code supplies writer cases and keeps ordered errors. |
| written_percentage, binary_fraction_percentage | lc_computed_percentage | K constructs the width payload. The layout provider owns the remaining default fields. |
| observe::engine_rows (private) | lc_observe_engine_rows | K schedules parent-before-child reads. The document provider computes styles. |
| disagreements (private) | lc_observe_disagreements | K compares and writes the diagnostic. Browser I/O belongs to captures. |
| declared, threshold (private) | lc_observe_declared, lc_observe_threshold | K supplies the authored child and threshold dimensions. |
| direction_control (private) | lc_observe_direction_control | K constructs the cases and checks extents under each rule. |

All output storage is lent for one call. A short buffer returns -1.
Discard the draft on failure. Only the successful prefix is published.
The Rust test functions remain the reference. The host currently supplies
engine styles, document arrangements, live captures and output allocation.
Scaffolding under oracle is excluded from coverage.
