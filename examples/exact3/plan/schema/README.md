# Format 7 schema group

Experimental lane for the four rows in coverage.csv. The table below is the
interface contract. Check coverage and evidence for implemented portions.
Join after the lead's types, entry, reader and writer in PLAN.md order.
The input owner lends UTF-8 for a synchronous build. The build owns its
canonical bytes, index, scratch and unpublished output. Publish only after
validation and successful generation. Discard scratch on failure or trap.
No mutable globals. The plan session owns table descriptors and cell arenas.
It retains static input through all lent reads and drops stores on release.

| Rust surface (families expand over format.json) | K interface | State and publication |
|---|---|---|
| build.rs main, Schema, Table, Field, Opcode, StdlibEntry, Codec | plan_schema_read, plan_schema_validate, plan_schema_generate | Build indexes canonical JSON. Emit only after shape, codec, reference and vocabulary checks. Other groups own collection, codec and code generators. |
| digest, core_abi_digest, table_digest | plan_digest, plan_core_abi_digest, plan_table_digest | Build strips prose, selects declarations and hashes in private storage. Publish one little-endian u64 on success. |
| FORMAT_DIGEST, FORMAT_VERSION, MAGIC | PLAN_FORMAT_DIGEST, PLAN_FORMAT_VERSION, PLAN_MAGIC | Generated immutable constants |
| Every enum including Stdlib, ALL, from_wire, name, from_name | Plan<Name>.wire, plan_schema_count, plan_schema_name, plan_schema_lookup | Sorted enum descriptors and declared variant bytes. Invalid lookup returns PLAN_NONE. |
| Stdlib arity, localized, params, min_arity, defaults, omitted, returns, StdlibDefault::{Number,Str} | plan_stdlib_arity, plan_stdlib_localized, plan_stdlib_params, plan_stdlib_min_arity, plan_stdlib_defaults, plan_stdlib_omitted, plan_stdlib_returns, PlanStdlibDefault | Build owns parameter and result spans, default tags and locale flag. |
| Opcode ALL, from_wire, Debug, operands, requires_pages, Operand::{U8,U16,U32,F64,Str,Enum,Idx} | PlanOpcode.wire, plan_schema_count, plan_schema_name, plan_opcode_operands, plan_opcode_requires_pages, PlanOperand | Declaration order defines byte. Names and operand targets belong to schema. |
| All <T>Id, <T>Range, iter, is_empty | u32, PlanRange, plan_range_iter, plan_range_is_empty | Validated plan indices. Caller owns cursor. |
| Plan, header fields, strings, code, data and each table, every <T>Row and field, Plan::<singular> | PlanHeader, lead's PlanStrings, byte arenas, Arena[PlanTable], Arena[u64], Plan<T>Row, plan_<table>_read | Caller passes descriptor, cells, static data and validated index. Wire bits retained. |
| Plan::str, code, bytes, each_code, each_bytes_mut | lead pool get, PlanCode/PlanBytes spans, plan_schema_visit | Session retains pools. Walk fields then rows, editing only owned cells. |
| rows::write, Row::WIDTH, read, Rows, Default, lent, len, is_empty, get, iter, to_mut, is_lent | plan_schema_generate, PlanTable.wire_size, plan_rows_new, plan_rows_lent, rows, plan_rows_get, plan_rows_iter, plan_rows_materialize, lent | Only a validating decoder may lend bindings/nodes. First edit copies the entire table. Failed allocation rolls back the private suffix. |
| RowsIter::next, next_back, size_hint, ExactSizeIterator, Rows::{Clone,Debug,PartialEq} | PlanRowsIter, plan_rows_next, plan_rows_next_back, back minus front, ordered row projections | Caller owns cursor, cloned cells and diagnostic sink. |
| Vec edits and to_mut edits | plan_<table>_append, plan_<table>_replace | Exclusive descriptor and cell loans. Commit after successful reservation. |
| tests/digest.rs | oracle vectors and unchanged Cargo tests | Rust owns inputs and expected answers only. |

Run ./check.sh in this directory. Use ./check.sh bench for paired optimized
core ABI digest samples from the same format.json byte slice, including JSON
parsing. Alternate order and compare medians and paired spread. No adoption
on a loss or inconclusive evidence.

## Using the typed rows

Run `./check.sh emit` from this lane to produce a verified scratch
`typed.lsrk`. Append `rows.lsrk` then that file to the lead's join.
For table name N (plural, as in JSON) use `PLAN_TABLE_<UPPER>`,
`PLAN_LAYOUT_<UPPER>` and the following calls. T is the Pascal case name.

```text
plan_rows_new(layout) -> PlanTable
plan_rows_lent(edit t, data, span, layout) -> bool
plan_rows_materialize(edit t, edit cells, data, layout, limit) -> bool
plan_N_read(t, cells, data, id) -> PlanTRow
plan_N_append(edit t, edit cells, data, value, limit) -> bool
plan_N_replace(edit t, edit cells, data, id, value, limit) -> bool
```

Pass `data: Slice[u8]` for lent bytes (empty for owned), `cells:
Arena[u64]` and `limit: u32` in total arena cells. Use `PLAN_NONE` for
no logical cap. The typed read requires a validated ID and store. For
unchecked indices use plan_rows_get with an editable cell slice, which
returns false on refusal. The session releases superseded runs with the
arena. Append in table order when possible to avoid relocating runs.
