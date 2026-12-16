# Links integration

## For the lead

At 03cc742837 the four assigned files occur only in links/coverage.csv.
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

The links group imports shared/plan_ref_types.lsrk and
shared/plan_ref.lsrk in plan_store.lsrk. CpLinksPlans supplies the
single allocation arena. Retain the allocation id in CpAdmitted.plan
through boot. Move it on success and release on refusal. Clone with
retain, resolve with payload and drop with release. Hold the same
exclusive loan across request, any exact-plan provider copy and answer.
The provider must pin each typed Plan at its nonzero payload id until
release reports that id. A weak-only split moves the payload.

Please wire all session and engine holders to this same table and
provider. app.rs:60,71,107 and style_snapshot/index.rs:36,56 and
style_snapshot/mod.rs:568,1310 in engine/core-engine use Arc directly.
publication.rs:34,108,164 already uses PlanRef and must share that
table. Direct Arc clones, weak observers and drops cannot be seen by
a K allocation id. Outside callers need a common handle API or a
bridge that observes all such operations. The no_std Rc holders need
the same protocol with source 1. The adapted std wrapper changes the
alias and cannot accept arbitrary Arc<Plan> unchanged. Keep links.rs
partial until the public boundary and those holders participate.

The group builds a separate owner with symbol prefix cpl_ and links
libplans.a once into the adapted package. The current parent join
does not supply the shared plan operations in its joined source.
Use that library once or include the shared declarations, operations
and owner once in the parent build. Do not create a table per session.
See oracle/holders.py for the native build and repro/plan_ref.rs for
the independently linked client.

Repeated is a borrowed caller-supplied closure with an editable core
turn. It can capture state. Its consumers are state.rs and state/rows.rs.
Product.bound_edges indexes the product's table. The membership test
is in inspection.rs. The lead's RunLink loan convention stays unchanged.
The census remains a separate integration blocker.
