## For the lead

The physical counts in coverage.csv agree with the lead inventory.
The parent ledger rendered all four rows and the in-memory join
succeeded again after merging 513a16a27. No outstanding schema or join requests.
CpSite is sufficient.

Use join.txt in order. The combined build provides CpSite, base_validate
and CE_WIDTH. The sites manifest includes SC_NONE, sc_flag, sc_node and
sc_computed. The standalone join checks this selection against the
unchanged source snapshots.

## Table contract

cp_sites_query accepts u32 facts, bytecode, an operation and three
arguments, and a disjoint mutable reply. Status 1 denotes invalid input
and 2 insufficient temporary space. Retry with more scratch and discard
the prior buffer. Query numbers are in query.lsrk. The 26-word header
has (count, word offset) pairs for nodes, bindings, arms, regions, defs,
uses, frames, slots, handlers, routes and state slots. The four remaining
words give terminal, string count, route hold slot and image support.
Use 0xffffffff for absent ids. See oracle/adapter/facts.rs for field
order. A binding key stores the wire ordinal plus 65536 for styles.
Direct string ids retain the plan pool identity. cp_sites_word classifies
their validated UTF-8 bytes for comparison. Value-domain and catalogue
facts come from the corresponding providers. All loans are synchronous.

The plan producer supplies structurally validated ids, acyclic regions
and parents, and disjoint tables. K checks bounds and tags again before
indexing. A row query may append a detached NodesRow to the projection.
That copy preserves the binding and handler ranges in the original plan.
The visibility census takes concatenated UTF-8 bytes and explicit key
sizes so embedded zero bytes cannot create an extra key.

## Integration

With the four Rust bodies replaced, the unchanged core-plan suite has
457 passes and one failure. The dependent exact-core-cost has 25 passes
and six ignored. The failing app_and_declared_fixture_plans reports a
different first line. The candidate contains 83 apps and 103 plans. The
committed census has 81 apps and 101 plans. The two additional primary
entries are frame and web-fixture/routes/appearance. Leave the upstream
ledger unchanged.
