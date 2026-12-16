# Imports group

The initial ledger follows the physical line counts in the lane brief.
The shared group inventory counts a final empty segment per file.

## For the lead

No shared layout change requested.

## Join and remaining dependencies

Import the packed input routines in [order](order) and the separate
member_join library. Each private call uses disjoint initialized loans.
`cli_import_scopes` expects exclusive adjacency ends and ordered target
IDs after removing direct declaration-shape edges. It returns the
postorder, -1 for storage, -2 for malformed data or -4 for a cycle.
`cli_import_reaches` uses the same representation including proposed
links and member loads. The loader still owns cycle diagnostics.
`cli_scope_of` selects insert, idempotent, local shadow or duplicate.
No shared CliImportScopes structure is needed for those operations.

The graph owner must supply the live loaded-unit table, declared names,
unique-name results, import annotations, dependencies and syntax leases
for K to replace the remaining Rust graph operations. The packages group
must publish declaration and local-view lookups. The session and paths
groups already supply context lookups and path containment. The current
Rust adapter still passes completed reads and borrows Rust-held ASTs.
See [the dependency inventory](../NEEDS.md) and the consumer requirements
in [the handoff](../LEAD-NOTES.md). No write to a sibling is required.
