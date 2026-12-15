# Design rows

This is the interface for the three paths delegated in [PLAN](../PLAN.md).
The [ledger](coverage.csv) records actual implementation and evidence.
Shared types come from the frozen sibling. A synchronous projection lends
one generation of syntax, interned spans, strings, types, declared fonts
and folded entries. No handle or edit loan crosses generations.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| rows::Left, words, roles, computed, reaches, reach | ClLeft, cl_rows_left_reaches, cl_rows_reach | Capture owns retained sets. Each query owns its closure |
| Row, attr, places, fonts, computed, within | ClRow with the same fields | Scan owns representative rows and ordered place lists until capture transfers them |
| Said, grouped, kept, typed | ClDesignSaid, cl_rows_grouped, cl_rows_kept, cl_rows_typed | Scan lends occurrences. K selects representatives and typing requests |
| Typing, new, pushed, eq | ClTyping, cl_rows_typing_new, cl_rows_typing_pushed, cl_rows_typing_eq | Generation owns immutable scope and shape handles. Push creates a new scope |
| Fonts, of, font_row | ClFonts, cl_rows_fonts_of, cl_rows_font_row | Scan retains class and own attribute IDs and the declared snapshot |
| Declared, new, FontFile | ClDesignDeclared, cl_rows_declared_new, file observations | Capture retains paths, resolved identities, u64 lengths and optional times through last query. Host supplies filesystem observations |
| Place, row, at, literal, element, order, index, plain | ClPlace with the same fields, cl_rows_place_plain | Group owns source and diagnostic spans and build order |
| Broken, row, error, check, first_failing | ClBroken, cl_rows_check, cl_rows_first_failing | Query owns candidates, before and after decisions and ordered failures. Caller owns published row/error pairs |
| inherit::dials, unsaid, unsaid_kind | cl_theme_inherit_dials, cl_theme_inherit, cl_theme_inherit_kind | Bound theme owns ordered inherited entries until the last read |
| Lowerer::inherited_attr, without_inherited, partition_inherited | cl_theme_inherit, cl_theme_inherit_partition | Lowerer owns stable kept and optional omitted attribute IDs |
| control_roles::Rows, of, all | ClRows, cl_control_roles_rows, cl_control_roles_all | Per-element branch storage is private. Class and own attributes borrow syntax |
| note_accent, unreachable | cl_control_roles_note_accent, cl_control_roles | Context owns contrast snapshot. K owns traversal, grouping and warning bytes through publication |

Run ./check.sh with RUST_TREE, LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR
and CARGO_TARGET_DIR from the port environment. The bench mode measures
alternating optimized batches of the same row queries and reports elapsed
nanoseconds and peak RSS. No performance threshold applies.
