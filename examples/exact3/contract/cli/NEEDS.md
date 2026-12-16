# Contract CLI dependencies

These are the remaining consumer requirements at the Rust pin. The CLI
imports each owner's published code unchanged under `vendor/`. Some
operations already have K implementations. A complete row also needs the
listed producer or consumer on the same lease. The entry for
serde_json uses the shared base work and local K for its remaining gaps.

Counts use the assigned inventory, including the final empty segment.
Each row contributes its whole size once per requirement. Counts overlap.
The CLI-owned side is tracked in [SEAMS.tsv](SEAMS.tsv).

At 03cc742837 the plan owner has supplied Plan, Code and Value loans,
the style owner has supplied nested theme binding and the lower owner
has supplied row, parameter and checked-app request operations.
The lower job still needs the actual checked inputs and phase-13
builder result. These providers accompany the schema leases,
style-tree batches, data stores, text measurement and layout jobs. The
consumer instructions in [LEAD-NOTES.md](LEAD-NOTES.md) describe how
to use those exports. Their availability does not close the enclosing
CLI rows.

| Type | Owner | K operation needed | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| `Plan lowering` | contract-lower | Supply the checked lowering and phase-13 builder result for cl_cli_plan_reply on wrappers, assertions, route pages and apps. The job, warning order and row helpers are available. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/forma_contract.rs` (813), `contract/cli/src/forma_import_css.rs` (583), `contract/cli/src/lean.rs` (1314), `contract/cli/src/lean/components.rs` (278), `contract/cli/src/lean/sharing.rs` (34), `contract/cli/src/map.rs` (1420), `contract/cli/src/retained.rs` (265), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/selection_sites.rs` (334), `contract/cli/src/session.rs` (391), `contract/cli/src/vnext.rs` (1254), `contract/cli/tests/it/docs.rs` (646), `contract/cli/tests/it/forma_rows_bound.rs` (475), `contract/cli/tests/it/forma_rows_check.rs` (1131), `contract/cli/tests/it/forma_rows_shorthand.rs` (131), `contract/cli/tests/it/forma_rows_style.rs` (209), `contract/cli/tests/it/forma_set_param.rs` (717), `contract/cli/tests/it/typescript.rs` (416), `contract/cli/tests/it/vocab.rs` (1482), `contract/cli/tests/it/vocab/entries.rs` (190) | 13857 |
| `File` | contract-syntax | Finish parsing and normalization from arbitrary source into the published document.lsrk lease. Supply cleared-file equality for retained results. File assembly, diagnostics and traversals are available. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/cache.rs` (249), `contract/cli/src/forma_contract.rs` (813), `contract/cli/src/forma_history.rs` (713), `contract/cli/src/forma_import_css.rs` (583), `contract/cli/src/forma_param_lines.rs` (220), `contract/cli/src/forma_rows.rs` (305), `contract/cli/src/grants.rs` (402), `contract/cli/src/lean.rs` (1314), `contract/cli/src/lean/components.rs` (278), `contract/cli/src/lean/sharing.rs` (34), `contract/cli/src/map.rs` (1420), `contract/cli/src/reach.rs` (246), `contract/cli/src/retained.rs` (265), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/selection_sites.rs` (334), `contract/cli/src/session.rs` (391), `contract/cli/src/style_sites.rs` (99), `contract/cli/src/vnext.rs` (1254), `contract/cli/tests/it/docs.rs` (646), `contract/cli/tests/it/vocab.rs` (1482), `contract/cli/tests/it/vocab/entries.rs` (190) | 13012 |
| `Checked` | contract-types | Populate checked.lsrk from the actual checker and expansion, including inferred types, purity, external tags and refusal sites. Lease storage and lookup are available. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/forma_gen.rs` (623), `contract/cli/src/lean.rs` (1314), `contract/cli/src/lean/components.rs` (278), `contract/cli/src/lean/sharing.rs` (34), `contract/cli/src/retained.rs` (265), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/vnext.rs` (1254) | 5542 |
| `Step and Trap` | exact-core-eval | Lower code and run it against borrowed scope operations. Return the trap, location and display detail. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/bake/mod.rs` (1422), `contract/cli/src/bake/tree.rs` (420), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/vnext.rs` (1254) | 4870 |
| `Value` | serde_json | Use base JSON tokens for query and history assembly. The journal reader also needs field-specific failures, exact stream offsets and error text. | `contract/cli/src/forma_contract.rs` (813), `contract/cli/src/forma_history.rs` (713), `contract/cli/src/forma_import.rs` (543), `contract/cli/src/forma_ops.rs` (373), `contract/cli/src/publication.rs` (574), `contract/cli/src/reach.rs` (246), `contract/cli/src/surface.rs` (183), `contract/cli/src/vnext.rs` (1254) | 4699 |
| `Design and Folding` | exact-forma | Lend parsed design and folded parameters, origins, theme names and digests for the same source generation. | `contract/cli/src/cache.rs` (249), `contract/cli/src/forma_export.rs` (350), `contract/cli/src/forma_gen.rs` (623), `contract/cli/src/forma_import_css.rs` (583), `contract/cli/src/omitted_sites.rs` (80), `contract/cli/src/retained.rs` (265), `contract/cli/src/selection_sites.rs` (334), `contract/cli/src/style_sites.rs` (99) | 2583 |
| `Directory walk` | exact-filesystem | Convert ordered metadata, reads, writes and directory completions into the caller’s pinned paths and bytes. | `contract/cli/src/forma_export.rs` (350), `contract/cli/src/forma_gen.rs` (623), `contract/cli/src/forma_import.rs` (543), `contract/cli/src/forma_import_css.rs` (583), `contract/cli/src/surface.rs` (183) | 2282 |
| `Runner` | exact-runner | Boot a compiled plan and drive collection, data, intersection and event checks through the public runner. | `contract/cli/tests/it/docs.rs` (646), `contract/cli/tests/it/vocab.rs` (1482) | 2128 |
| `Sites` | contract-lower | Publish a mapped lease of sites, provenance, source identifiers and folded token mappings for the compiled plan. | `contract/cli/src/map.rs` (1420), `contract/cli/src/omitted_sites.rs` (80), `contract/cli/src/selection_sites.rs` (334), `contract/cli/src/style_sites.rs` (99), `contract/cli/src/surface.rs` (183) | 2116 |
| `Analysis` | contract-analyze | Analyze the synthesized wrapper and return analysis or ordered errors for lowering. | `contract/cli/src/assert_scenarios.rs` (1420) | 1420 |
| `DTCG and Pen` | exact-forma | Produce dtcg output and reimport_against, dtcg::import_with and pen::import_with rows together with the caller’s baseline. | `contract/cli/src/forma_export.rs` (350), `contract/cli/src/forma_import.rs` (543) | 893 |
| `StyleNodeRef::computed_row` | exact-kernel-style | Lend computed direction and inherited font size to cli_layout_text via ks_style_node_ref_computed_row. | `contract/cli/src/bake/layout.rs` (632) | 632 |
| `Directory` | exact-filesystem | Use the vendored directory operations and retain the handle, completion and release state for each bounded walk. | `contract/cli/src/workspace_policy.rs` (520) | 520 |
