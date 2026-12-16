# Imports group

The initial ledger follows the physical line counts in the lane brief.
The shared group inventory counts a final empty segment per file.

## For the lead

Please publish the loaded-unit view from the graph group alongside
CliSourceUnit. Proposed CliLoadedUnit fields, all u32 IDs, in order
are generation, source, syntax_lease, syntax_root, targets, parts,
declared, unique_names, aliases, edge_errors and refused. The generation must
pin the syntax tree, IDs and lists through scope publication or abort.
Use CliPart and the existing source rows for parts and source. The
unique_names map needs ordered (kind, local, qualified) rows. The
imports group cannot define this graph-owned layout. See
[the missing consumer](repro/uses.lsrk).

For [members](repro/members.lsrk), expose syntax_lease as a u32
index into the graph-owned pin table. It must keep source spans and
component IDs stable through share_members and splice_members, then
permit one move of each member block. The block must not be consumed
if any owner or duplicate check fails.

For [packages](repro/packages.lsrk), the graph and watch owners
need a CliDesignPublication with source_table, consulted, absent
and digests as u32 store IDs. Please expose consulted as the mutable
consultation list ID. Record each read and optional absence before
a later failure. Publish source IDs and digests only on success.

For [library](repro/library.lsrk), let a CliLoadedUnit.syntax_root
expose ordered components, uses and per-use name and alias IDs, tied to
the same syntax_lease. It must distinguish failed parses from misses
and keep the published rows live across recursive re-exports.

For [refused](repro/refused.lsrk), let the refused u32 ID on
CliLoadedUnit refer to the existing CliRefused row. The graph owner needs
to append and truncate its diagnostics, hidden names and data_words
as a unit on rollback. A copied batch cannot encode that transition.

For [entry_file](repro/entry_file.lsrk), please supply a
CliHeldEntry with directory, root, path and key as u32 IDs. The
directory must be a live, single-use handle through read completion.
Use the existing CliEntrySource only for the resolved key and text.

For [helpers](repro/helpers.lsrk), CliLoadedUnit.declared must
identify an ordered list of (kind, spelling) u32 pairs including the
vnext enum vocabularies and data declarations before functions.
Provide the matching builtin type and plan roster lease IDs.

For [home](repro/home.lsrk), supply a CliCanonicalPath view
with u32 IDs for the given spelling, canonical path, canonical app and
linked origin from one session. Keep the given parent distinct from
the canonical leaf when the root is a symlink.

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

Stage fix_walk.lsrk with shared.lsrk, workspace_policy.lsrk and
text.lsrk. Keep the written edges separate from the fix edges.
cli_reached_with_fixes takes one exclusive end per unit followed by
the written edge IDs. Each proposed fix supplies its unit, number of
lines, exclusive path end and exclusive added-edge end. The two
result loans are one byte per unit and one byte per fix. Preserve
the input order, read only after success and resolve reached errors
even if the write bit is clear.
