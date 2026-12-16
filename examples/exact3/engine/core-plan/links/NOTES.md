# Links integration

## For the lead

At 513a16a27 the four assigned files occur only in links/coverage.csv.
I verified the 115-file aggregate with oracle/ledger.py --all. The R6
duplicate report applies to the older parent ledger. Keep the separate
inventory and the single group claim.

No shared record edits are needed. links/join.txt keeps the standalone
fields and number files as the lead requested. We now use unchanged
base 006 files, including the Unicode flag and page tables. The parent
selects decimal, text, base_compare and integral providers once. The
local catalogue still maps the pinned portable property names and kinds.
Rust's store checks all 65,536 ordinals and replay covers every name.

The four links entry points named by PLAN.md remain cp_regions_with,
cp_carried_kind, cp_column and cp_publish. The optional cp_links_compare
ABI now takes an edit Slice[u64] for its cursor, with a two-word header
and an arity and child index per frame. Regenerate bindings. The
independent cp_links_scan cursor remains two u32 words. Its operations
and the admission request encoding are unchanged.

Shared PlanRef ownership remains in Rust. Clones by engine/core-engine
and copy-on-write via PlanRef::make_mut can bypass a per-session count.
The public alias and all holders need one common lifetime protocol.
See repro/plan_ref.rs and the lane BLOCKERS.md. The original census
remains a separate integration blocker.
