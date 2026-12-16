# Plan schema integration

## For the lead

The build script now gets its companion arguments from handoff.lsrk.
Keep the lead's types unchanged. PlanSchemaView is six u32 token
positions in a validated canonical declaration tape. The fields are
version, header, tables, enums, opcodes and stdlib. A missing header
uses the byte length of the tape. PlanSchemaArguments counts the
published words and bytes while writing a candidate. Use a single
synchronous loan for the bytes, token ends and view. Do not persist
positions across a build.

If codec and code need a shared build API, publish PlanSchemaView
from handoff.lsrk with plan_schema_view(s, ends) and the get, count,
nth, flag and slot accessors over the same tape. A table and field
are token positions. The Rust declarations in the schema overlay
only transport arguments to the two Rust companion APIs. No new
shared layout for the Cargo bridge is needed.

The hosted check consumes envelopes/order unchanged for plan_env_build.
K writes collection.rs, account_collection.rs and paged_collection.rs
in stock order. The three byte ranges in the envelope result occur
in a different order. Keep plan_schema_section in front of the writes.
Bundling the envelope implementation in the test host does not change
the crate join order. The lead already includes envelopes once.

If plan_schema_build returns a refusal below -1, retry with
plan_schema_reason(input, edit stage, edit ends, edit canonical,
edit dst). Positive lengths give the UTF-8 cause. Retain it until
stage[0] is reached. Operation 7 stops immediately. For operation
17 complete all earlier host actions first. A failed earlier action
wins. On a short buffer (-1) grow scratch and retry. No outputs
from a failed plan_schema_build may be used.

## Rows

The new schema consumer imports shared/records.lsrk and shared/rows.lsrk.
It passes two PlanBytes spans through an edit Slice[PlanBytes], materializes
one table, replaces and appends in the caller's arena, and leaves the
other table lent. The existing wire and rows source files are unchanged.
The lead's shared/tables.lsrk now provides the typed readers and edits.

One capability holds back plan/build/rows.rs (138 lines). A caller of
Rows::to_mut receives an exclusive growable Rust Vec loan. It can edit,
grow or replace that storage after the K call. Keep the Rust owner at
this boundary until callers use the named session operations. The
minimal [arena return](repro/row_loan.lsrk) is rejected with LSR1012
on 3214567e. Moving the allocation out would leave Rows without its owner.
