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
