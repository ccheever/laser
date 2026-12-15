## For the lead

Use the physical source lengths from the pin. The four counts in
GROUPS.tsv's sibling coverage.csv include an extra trailing empty line.
CpSite is sufficient. No change requested.

Use join.txt in order after the lead's base_validate, CE_WIDTH and
CpSite. The standalone join extracts sc_node, sc_computed and their
prerequisites unchanged from kernel/schema. vendor/schema/selected.lsrk
contains those declarations for the lead join.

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
