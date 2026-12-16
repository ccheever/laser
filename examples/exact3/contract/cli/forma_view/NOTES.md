# Integration

Join in sources.txt order, after the schema and the two Forma providers.
Use cli_fv_resolve for the server query since projection owns cli_resolve.
See LLP 0041.004 for portable extents and LLP 0037 for checked publication.

## For the lead

Please expose the loaded CliAppParams lists for a pinned generation.
We need the param default's source ID, line, column and identity,
package source ID and home, file paths, token keys and full names. For the
same generation we need a token's two scheme values per tuple, its
level and presentation, and an icon's mapped use sites. A package
walk needs directory entry kind, canonical path, read outcome and
error bytes from the graph owner. Existing IDs in shared.lsrk
identify these lists but do not expose their contents here.

The published boundary is the validated writer in dispatch.lsrk.
Op 17 checks acceptance and incremental bytes, 18 writes token
explanations and 19 writes description metadata. The caller still
assembles server replies. These are partial entries for the plan.
Use the order in sources.txt and stage the two providers as in
oracle/stage.py. The group has no new shared schema.

The forma_params directory contains a ledger only at the merged
revision. The forma_edit packet reader handles request spelling
and edits. This consumer begins with already decoded exact_forma
operations and files_json results, neither of which that reader
publishes as a view loan. The stand-ins in oracle/adapter/fv.rs
pack completed callbacks, tokens, parsed lines and snapshot data.
The CLI diagnostic producer stores compile errors. The answers here
carry exact_forma diagnostics, which have a different wire shape.

The remaining provider needs are loaded param rows, graph
and site leases, the typed fold and dual-scheme values, lookup and
presentation on the server snapshot, and directory and confined
file effects. No permission to change other groups was assumed.

For tuple queries, stage tuple_rows.lsrk and tuple_index.lsrk beside
the root, lift the two imports of tuples.lsrk and append its body
after the sources.txt join. The group owns CliFvTrace. No other
group needs this private index. The two loans to cli_fv_tuples are
the original by_tuple arrays and axes. An edge is a token ordinal.

Stage assets/rows.lsrk as asset_rows.lsrk and lift its import from
assets/plan.lsrk. Append the body from that file. The
cli_fv_asset_plan entry accepts the listing size, three counts and
the borrowed path rows. Each result gives a root ordinal, optional
watch metadata and ordered file ordinals. Serve those reads with
read_confined and pass the results to operation 26.

Append uses/query.lsrk for cli_fv_icon_query. Operation 29 gives
the icon and param indices or null. Operation 30 consumes a provider
outcome. Its argument selects success (0), compilation (1), map (2)
or site failure (3). Lift no imports for this file.

For located diagnostics, stage the exact lowerer declarations with
relocation/stage_relocation.py. The new cli_fv_relocate loan begins
with the design path, raw diagnostic and counts of files, packages
and param rows. File paths are followed by package source ID and
home pairs. Param rows supply the default line, column, source ID,
identity, internal token and displayed name. No callback or shown
index is required. The host still supplies the loaded generation.
