# Links integration

## For the lead

At e8e8008207 the four assigned files occur only in links/coverage.csv.
I verified the 115-file aggregate with oracle/ledger.py --all. The R6
duplicate report applies to the older parent ledger. Keep the separate
inventory and the single group claim.

The frozen records are unchanged. links/join.txt keeps the standalone
fields and number files as the lead requested. We now use unchanged
base 007 files, including the Unicode flag and page tables. The parent
selects decimal, text, base_compare and integral providers once. The
local catalogue still maps the pinned portable property names and kinds.
Rust's store checks all 65,536 ordinals and replay covers every name.

The four links entry points named by PLAN.md remain cp_regions_with,
cp_carried_kind, cp_column and cp_publish. The optional cp_links_compare
ABI now takes an edit Slice[u64] for its cursor, with a two-word header
and an arity and child index per frame. Regenerate bindings. The
independent cp_links_scan cursor remains two u32 words. Its operations
and the admission request encoding are unchanged.

cp_links_source_table now supplies 640 source descriptors and all
4,480 successor indices in one loan. The index is the preset in the
upper bits and the set of applied operations in the lower seven.
For kept rows, occurrences and occurrence pass 1, 2 and 3 respectively
to cp_links_forest. The host supplies whether the program can be
borrowed as a Forest. K selects None for absent rows and Malformed at
pc 0 for a failed render or occurrence lookup.

Keep the PlanRef seam open. Please declare a shared plan handle and
retain, clone-on-write and release operations in shared/ once all
holders can use the same allocation. CpAdmitted.plan must name that
handle through successful boot. Release it on an admission error.
IntoPlan already selects the transfer policy in K. An independent
Arc/Rc clone or a weak holder can outlive the local slot, including
a last release on another thread. A local counter cannot substitute
for that protocol. See repro/plan_ref.rs and the lane BLOCKERS.md.

Repeated is a borrowed caller-supplied closure with an editable core
turn. It can capture state. Its consumers are state.rs and state/rows.rs.
Product.bound_edges indexes the product's table. The membership test
is in inspection.rs. The lead's RunLink loan convention stays unchanged.
The census remains a separate integration blocker.
