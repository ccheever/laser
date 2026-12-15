# List admission, geometry and cell programs

This group owns the three list sources in GROUPS.tsv. The frozen schema
in ../types.lsrk supplies CpMargin and CpOptions. Each call borrows its
inputs synchronously. A successful call publishes only the returned prefix.
A refusal publishes nothing. Session releases the backing storage with
the list. No operation yields or spends a session credit.

| Rust interface | K interface | State and lifetime |
|---|---|---|
| lists::EXTENT, VIEW | CP_LISTS_EXTENT, CP_LISTS_VIEW | Immutable diagnostic bytes and synthetic declaration |
| lookup, owned_option | cp_lists_lookup, cp_lists_owned_option | K selects a lowering or property classification |
| uses_window, enabled, fallback_eager | cp_uses_window, cp_lists_enabled, cp_lists_fallback | K scans borrowed binding facts in declaration order |
| Options, Options::read, estimate, initial, margin, follow_end | CpOptions, cp_options | K stages all four values and the referenced margin before publication |
| Margin, Default, parse, resolve | CpMargin, cp_margin_default, cp_margin_parse, cp_margin_resolve | K owns both binary64 values and unit tags by value |
| every_value | cp_lists_every_value | K tests the literal or closed alternatives against the selected predicate |
| window_regions, window_arms | cp_lists_window_regions, cp_lists_window_arms | K builds ordered region pairs, arm owners and filled definition set |
| inspect | cp_lists_inspect | K owns row and box checks and emits ordered reasons paired with admission sites |
| repair, repair_for | cp_lists_repair, cp_lists_repair_for | K owns the advice table and append order |
| cells::pads_rows, rules | cp_cells_pads_rows, cp_cells_rules | K selects implied defaults and appends ordered rule descriptors |
| cells::select, authored | cp_cells_select, cp_cells_authored | K binds declaration fields and dispatch for the lifetime of the program |
| Cells::get, apply | cp_cells_dispatch, cp_cells_apply | K checks program kind and emits ordered implied fields on rendered nodes |
| lists::index | CpSizeIndex | Separate lead group owns the included geometry sources |

The adapter translates typed handles, borrows plan, bytecode, theme, style
and region provider facts, and passes operations to the original authored
renderers. Session owns the mounted graph. This table describes the target
interface. See coverage.csv for what runs today.

Run `RUST_TREE=... ./check.sh` in the pinned environment. The benchmark
`./check.sh bench` measures alternating optimized parse and resolve calls
on the same margin corpus with a checksum, raw elapsed time and peak RSS.
