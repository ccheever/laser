# Exports of the plan crate's K

Stable for other crates: the names, field order and field types below
do not change. A changed layout is published as a new record. Import
from the file named; do not copy the declarations.

## shared/records.lsrk

| Record | Fields |
|---|---|
| PlanBytes | offset: u32, len: u32 |
| PlanTable | first: u32, rows: u32, width: u32, lent: bool, source: PlanBytes, wire_size: u32 |
| PlanRowsIter | front: u32, back: u32 |

## shared/rows.lsrk

All return false or PLAN_NONE (4294967295) on a refused input; none has
a precondition.

| Function | Result |
|---|---|
| plan_rows_new(layout: Slice[u8]) -> PlanTable | an empty owned table; wire_size 0 for an invalid layout |
| plan_rows_lent(edit t: PlanTable, data: Slice[u8], span: PlanBytes, layout: Slice[u8]) -> bool | t lends whole rows of data[span] |
| plan_rows_fits(t: PlanTable, cells: Arena[u64], data, layout: Slice[u8]) -> bool | the descriptor is consistent with its storage |
| plan_rows_get(t: PlanTable, cells: Arena[u64], data, layout: Slice[u8], id: u32, edit row: Slice[u64]) -> bool | row id's fields, one u64 each |
| plan_rows_iter(t: PlanTable) -> PlanRowsIter | a cursor over every row |
| plan_rows_next(edit it: PlanRowsIter) -> u32 | the next row id from the front, or PLAN_NONE |
| plan_rows_next_back(edit it: PlanRowsIter) -> u32 | the next row id from the back, or PLAN_NONE |
| plan_rows_copy(edit t: PlanTable, edit cells: Arena[u64], data, layout: Slice[u8], limit: u32) -> bool | t's rows copied to the end of cells; t then owns them |
| plan_rows_materialize(edit t: PlanTable, edit cells: Arena[u64], data, layout: Slice[u8], limit: u32) -> bool | a lent t copied into cells; an owned t checked |
| plan_rows_replace(edit t: PlanTable, edit cells: Arena[u64], data, layout: Slice[u8], id: u32, row: Slice[u64], limit: u32) -> bool | row id set, after materializing |
| plan_rows_append(edit t: PlanTable, edit cells: Arena[u64], data, layout: Slice[u8], row: Slice[u64], limit: u32) -> bool | a row added at the end, relocating t if it is not the arena's tail |
| plan_rows_equal(a, b: PlanTable, cells: Arena[u64], data, layout: Slice[u8]) -> bool | same rows, field by field |
| plan_schema_wire_row(data, layout: Slice[u8], index: u32, edit row: Slice[u64]) -> bool | one wire row of data decoded |

See shared/README.md for the Rust each replaces and the import rules.
