# Stable K exports in shared/

A published record keeps its name and field layout. A change is a new
record. Functions keep their names, parameters and results. Import each
record from the module that defines it, and LoSpan from types.lsrk.
Check both targets with `bash shared/check.sh`.

## shared/unit_catalog.lsrk

Published 2026-12-15 under compiler 335a4d45 for the unit catalog seam.

| Name | Kind | Contract |
|---|---|---|
| LoCatalogUnit | record | One unit row: 17 LoSpan fields (id, source, check, prepare, build_prepare, tool_build, publishes, builds, package, awaited_reason, awaited_until, awaited_diagnostic, exclusive, prebuilt, paths, requires, readings), 7 u64 options (hourly_seconds bits, budget_ms, linux_budget_ms, measured_ms, max_format_files, simulator_slots, unavailable_exit bits), then present, flags, gate and platform as u32. Bits and tags are documented in the file. |
| LoCatalogPackage | record | name, directory, dependencies (label rows of names), member. Rows are in strictly increasing name order. |
| LoCatalogCopy | record | file, at, check, package, prepare of one table in a copied file. |
| lo_catalog_size(units, packages, copies, labels, numbers: u32) -> u64 | fn | Words in the host projection. |
| lo_catalog_load(w, text, edit units, edit packages, edit copies, edit labels, edit numbers) -> u64 | create | Validates the whole projection, then clears and fills the five arenas. Returns 0, or one plus the first refused word. A refused projection leaves the arenas unchanged. When an arena refuses a row, the arenas hold the rows stored before it. At most 65535 units, packages and copies and 1048575 labels and numbers (changed from 16777215 on 2026-12-16, before any consumer outside units). |
| lo_catalog_store(units, packages, copies, labels, numbers, edit w) -> u64 | fn | Writes the projection back. A short loan returns the size and writes nothing. |
| lo_catalog_unit_add(edit units, u) -> u32 | create | Appends a row and returns its index, or 0xffffffff. |
| lo_catalog_find(units, text, id) -> u32 | find | First row with this id, or 0xffffffff. |
| lo_catalog_package(packages, text, name) -> u32 | find | Binary search by name, or 0xffffffff. |
| lo_catalog_set_gate / lo_catalog_set_platform / lo_catalog_set_flags(edit units, index, value) -> bool | edit | `requires` an index in range and a valid tag or flag set. A refused precondition stops the call before any edit: a native test traps with a contract violation, and a wasm32 export returns status 4 without writing its result. Check the index and value first when a refusal is an expected outcome. |
| lo_catalog_gate, lo_catalog_price, lo_catalog_hourly_host(u) | query | Unit::gate, Unit::price, Unit::hourly_host. |
| lo_catalog_command_compare(text, a, b) -> u32 | query | Unit::command order: preparation then check, absent first; 0 less, 1 equal, 2 greater. |
| lo_catalog_compare, lo_catalog_equal, lo_catalog_span, lo_catalog_word, lo_catalog_absent, lo_catalog_is_absent | helpers | Span comparison and the one-word span form (start in the high half, all ones absent). |

The host projection is five count words (units, packages, copies,
labels, numbers), then 28 words per unit, 4 per package, 5 per copy, one
per label and one per number. Each span is one word. The host keeps the
words between invocations. Only K writes them: through lo_catalog_store,
or through a converter that the check compares field by field.

Host entries in shared/unit_catalog_test.lsrk exercise the module on
both targets: lo_catalog_roundtrip, lo_catalog_apply (find, package,
three edits) and lo_catalog_query. The Wasm replay also loads a catalog
at each count limit and one past it.

Adopted by units/report.lsrk, which loads the catalog for the budget
report (see LEAD-NOTES.md).

## shared/unit_controls.lsrk

Published 2026-12-16 under compiler 335a4d45 for the named timing
controls seam: the `BTreeMap<String, Vec<bool>>` that
`receipt::Inputs::changed_readers` builds and `Units::select` reads.

| Name | Kind | Contract |
|---|---|---|
| LoControlRow | record | path (LoSpan into the text) and hits (LoSpan into the hit arena, one byte per catalog unit, 1 when that unit's reading of the file changed). Rows are in strictly increasing path byte order. |
| lo_controls_size(rows, units: u32) -> u64 | fn | Words in the host projection. |
| lo_controls_load(w, text, edit rows, edit hits) -> u64 | create | Validates the projection, then clears and fills both arenas. Returns 0, or one plus the first refused word. A refused projection leaves the arenas unchanged. When an arena refuses a row, the arenas hold the rows stored before it. At most 65535 rows and 65535 units. |
| lo_controls_store(rows, hits, units, edit w) -> u64 | fn | Writes the projection back. A short loan returns the size and writes nothing. |
| lo_controls_add(edit rows, edit hits, text, path, flags) -> u32 | create | Appends a row after every existing path; nonzero flags store 1. Returns the index, or 0xffffffff when the path is out of order or outside the text, the flag count differs from the first row, or storage fails. |
| lo_controls_find(rows, text, path) -> u32 | find | Binary search by path bytes, or 0xffffffff. |
| lo_controls_hit(rows, hits, row, unit) -> u32 | query | 0 or 1, or 0xffffffff for a unit outside the row. `requires row<rows.len`. |
| lo_controls_set(rows, edit hits, row, unit, value) -> bool | edit | Sets or clears one hit; false for a unit outside the row. `requires row<rows.len`. |
| lo_controls_all(rows, hits, row) -> bool | query | Every hit of the row is set. `requires row<rows.len`. |
| lo_controls_widens(rows, hits, text, path) -> bool | query | Units::select on one control file: true without a row; with a row, true only for Cargo.lock with every hit set. `controls: None` behaves as a map with zero rows. |
| lo_controls_selected(rows, hits, text, path, unit) -> u32 | query | Units::select for one changed path and unit: 0 no row (Rust asks Units::reads), 1 changed, 2 unchanged, 3 unit outside the row. |

The host projection is two count words (rows, units), one path span per
row, then ceil(units/64) bit words per row: bit i of word i/64 is unit i,
and padding bits are zero. A refused precondition behaves as in the
catalog: a native test traps, a wasm32 export returns status 4.

Host entries in shared/unit_controls_test.lsrk exercise the module on
both targets: lo_controls_roundtrip and lo_controls_apply (find, hit,
set, all, widens, selected, add).

