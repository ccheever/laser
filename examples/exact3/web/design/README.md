# Development design sessions

This group owns web/src/tokens.rs. See [coverage](coverage.csv) for
implementation status. The table describes the intended interface.
Use the lead's types.lsrk unchanged. A zero optional index is absent.
An edit borrows its generation until dropped or consumed. Only a successful
publication or an accepted edit can promote a candidate. Reset invalidates
all outstanding candidates even when their source text still matches.

| Rust | K | Ownership |
|---|---|---|
| retained | web_design_retained | Design writes the region function into caller storage |
| EditScripts, Store, Compare, Default, route | WebEditScripts, web_design_route | Installed shape owns five parts and optional tab policy per file. Comparison holds a baseline identity, last verdict per file and cumulative byte count |
| Design, read, read_fragment, read_session | WebDesign, web_design_read | Session pins launch and current source, imports and selected design. Fragment and selection are session options |
| launch_copy, accepted_copy, replacement | web_design_copy, web_design_replacement | Fresh session owns new revision and pins the selected immutable inputs and cache |
| publish | web_design_publish | Publication supplies build results. Design promotes the successful launch and isolates accepted paint |
| prepare, prepare_token_edit, prepare_ranged_token_edit | web_design_prepare_token_edit, web_design_range | Preparation owns the speculative rewrite, comparison and table. prepare checks imports first |
| TokenEdit, table, design, design(), requires_reopen | WebTokenEdit.table, .design, .reopen | Checked candidate pins design, shape, assets, paint and base until consumed |
| accept_token_edit | web_design_accept_token_edit | Session invalidates siblings and promotes only an in-place edit |
| selected_design, source, app | WebDesign.design_path, .current, .source, .app | Read-only session views |
| source_at, source_overlays, check_imports | web_design_source_at, web_design_overlays, web_design_check_imports | Session owns ordered import preimages. Entry comes first |
| prepare_source, prepare_source_edit, prepare_checked_source_edit | web_design_prepare_source | Preparation checks selected path, compiled preimages and compatibility before transferring the candidate |
| SourceEdit, table | WebSourceEdit.table | Candidate pins source, imports, assets, shape and paint at base |
| accept_source, reset | web_design_accept_source, web_design_reset | Session advances revision and promotes a checked source or restores launch pins |

The edits group owns paint updates. Publication owns the build, output
and census. Contract and Forma own compilation and authored edits. Design
consumes their results and owns compatibility and revision policy.
Run ./check.sh with the environment in ../../PORTING.md and RUST_TREE
pointing at the reference. The named benchmark will alternate optimized
Rust and K on the same region writer inputs, checking both output forms
and recording raw times and memory. No performance gate applies.

Oracle and adapter currently have zero lines.
