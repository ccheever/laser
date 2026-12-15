# Apple link-map ledger

The symbols group owns the three paths in coverage.csv. This is the interface
for publication and measurement in the joined tool. Each synchronous K call
borrows its inputs, builds private scratch, publishes one result and drops all
temporary storage. The caller owns the returned bytes. Indices and lengths
are u32 and charges are u64.

| Rust item | K counterpart and ownership |
| --- | --- |
| Ledger, UNOWNED, BUILD_PATHS | AtLedger and AtLedgerEntry projection of sorted names and byte counts. K owns the names, including the two fixed group labels. |
| rust_crate | at_ledger_rust_crate returns a borrowed span in the original symbol. |
| of_link_map, group | at_ledger_of_link_map and at_symbols_group own section state, object index, classification, totals and first error. |
| of_bundle, resources | at_ledger_bundle owns the map and resource walk. Host lends file bytes, directory entries and metadata. |
| FORBIDDEN, SENTINELS | at_symbols_rules and at_symbols_sentinels own ordered static strings. |
| Held (group, name, owned, inlined, named) | AtSymbolsHeld counters keyed by K rule ordinal, ordered by group and name. |
| Forbidden (objects, crates, sentinels, unread), forbidden | at_ledger_forbidden owns ordered object reports, held rows, reached counters and the first unread symbol with totals. |
| Forbidden::findings, copied_engine_findings, named_only, table | at_ledger_render owns filtering, ordering, totals, padding and text. |
| v0::Named (defined, over, types, instantiated), read | at_symbols_read owns the grammar stack, cursor, references and ordered role spans borrowed from the symbol. |
| executable_bytes, components, check | at_ledger_executable_bytes, at_ledger_components and at_ledger_check own aggregation, ceiling comparison and ordered diagnostics. |
| live_symbols | at_ledger_live_symbols owns strict parsing and returns borrowed byte spans or the first error. |
| product_link_map | at_ledger_product_link_map owns path selection and diagnostics. The host reads the requested file. |

Run ./check.sh with the port environment and RUST_TREE set. Run ./check.sh
bench for paired optimized timings of crate-root extraction on the same corpus.
Compare elapsed ns for complete passes, including the borrowed result check.
Record process peak RSS and keep the Rust implementation regardless of timing.
