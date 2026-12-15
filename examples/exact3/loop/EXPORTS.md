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
| lo_catalog_load(w, text, edit units, edit packages, edit copies, edit labels, edit numbers) -> u64 | create | Validates the whole projection, then fills the five arenas. Returns 0, or one plus the first refused word with the arenas unchanged. |
| lo_catalog_store(units, packages, copies, labels, numbers, edit w) -> u64 | fn | Writes the projection back. A short loan returns the size and writes nothing. |
| lo_catalog_unit_add(edit units, u) -> u32 | create | Appends a row and returns its index, or 0xffffffff. |
| lo_catalog_find(units, text, id) -> u32 | find | First row with this id, or 0xffffffff. |
| lo_catalog_package(packages, text, name) -> u32 | find | Binary search by name, or 0xffffffff. |
| lo_catalog_set_gate / lo_catalog_set_platform / lo_catalog_set_flags(edit units, index, value) -> bool | edit | `requires` an index in range and a valid tag or flag set. A refused precondition edits nothing. |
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
three edits) and lo_catalog_query.
