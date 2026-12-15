# Contract CLI dependencies

These are the remaining consumer requirements at the Rust pin. The CLI
imports each owner's published code unchanged under `vendor/`. Some
operations already have K implementations. A complete row also needs the
listed producer or consumer on the same lease. The entry for
serde_json uses the shared base work and local K for its remaining gaps.

Counts use the assigned inventory, including the final empty segment.
Each row contributes its whole size once per requirement. Counts overlap.
The CLI-owned side is tracked in [SEAMS.tsv](SEAMS.tsv).

| Type | Owner | K operation needed | Rows waiting | Lines |
| --- | --- | --- | --- | ---: |
| `Plan lowering` | contract-lower | Lower wrappers, assertions, route pages and checked apps with ordered warnings, expanded row deletes and reusable row identities. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/forma_contract.rs` (813), `contract/cli/src/lean.rs` (1314), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/vnext.rs` (1254), `contract/cli/tests/it/control_roles.rs` (385), `contract/cli/tests/it/forma_rows_bound.rs` (475), `contract/cli/tests/it/forma_rows_check.rs` (1131), `contract/cli/tests/it/forma_rows_shorthand.rs` (131), `contract/cli/tests/it/forma_rows_style.rs` (209), `contract/cli/tests/it/forma_set_param.rs` (717), `contract/cli/tests/it/typescript.rs` (416) | 8619 |
| `File` | contract-syntax | Produce the complete parsed file with stable spans, components, attributes, statement children and ordered parse errors. Keep the AST lease alive during edits, lookups and expansion. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/forma_contract.rs` (813), `contract/cli/src/forma_history.rs` (713), `contract/cli/src/forma_param_lines.rs` (220), `contract/cli/src/forma_rows.rs` (305), `contract/cli/src/grants.rs` (402), `contract/cli/src/lean.rs` (1314), `contract/cli/src/reach.rs` (246), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/vnext.rs` (1254), `contract/cli/tests/it/tests_decl.rs` (1220) | 8261 |
| `Plan` | exact-plan | Expose leased tool, module, expression, resource and view rows. Return the updated plan after hatch, face and substitute writes. | `contract/cli/src/agent_manifest.rs` (849), `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/bake/mod.rs` (1422), `contract/cli/src/bake/tree.rs` (420), `contract/cli/src/reach.rs` (246), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/vnext.rs` (1254) | 5965 |
| `Step and Trap` | exact-core-eval | Lower code and run it against borrowed scope operations. Return the trap, location and display detail. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/bake/mod.rs` (1422), `contract/cli/src/bake/tree.rs` (420), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/vnext.rs` (1254) | 4870 |
| `Value` | exact-plan | Own compound values across evaluation, cache and frame writes. Preserve aliases and equality. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/bake/mod.rs` (1422), `contract/cli/src/bake/tree.rs` (420), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/vnext.rs` (1254) | 4870 |
| `Checked` | contract-types | Expose checked expressions, purity and external-call tags, typed expansions and refusal locations on the file lease. | `contract/cli/src/assert_scenarios.rs` (1420), `contract/cli/src/lean.rs` (1314), `contract/cli/src/route_pages.rs` (354), `contract/cli/src/vnext.rs` (1254) | 4342 |
| `Value` | serde_json | Use base JSON tokens for query and history assembly. The journal reader also needs field-specific failures, exact stream offsets and error text. | `contract/cli/src/forma_contract.rs` (813), `contract/cli/src/forma_history.rs` (713), `contract/cli/src/forma_ops.rs` (373), `contract/cli/src/publication.rs` (574), `contract/cli/src/reach.rs` (246), `contract/cli/src/vnext.rs` (1254) | 3973 |
| `rows::Row` | contract-lower | Return source-linked written and implicit rows, physical style IDs and control warnings. | `contract/cli/src/forma_rows.rs` (305), `contract/cli/tests/it/control_roles.rs` (385), `contract/cli/tests/it/forma_rows_bound.rs` (475), `contract/cli/tests/it/forma_rows_check.rs` (1131), `contract/cli/tests/it/forma_rows_shorthand.rs` (131), `contract/cli/tests/it/forma_rows_style.rs` (209) | 2636 |
| `StyleTree` | exact-kernel-style | Apply a batch atomically, exposing roots and typed kernel errors. Need ks_style_tree_apply. | `contract/cli/src/bake/mod.rs` (1422), `contract/cli/src/bake/tree.rs` (420) | 1842 |
| `DataSource and Store` | exact-data-seam | Dispatch data reads and retain answers across boot and refresh. | `contract/cli/src/bake/mod.rs` (1422) | 1422 |
| `Analysis` | contract-analyze | Analyze the synthesized wrapper and return analysis or ordered errors for lowering. | `contract/cli/src/assert_scenarios.rs` (1420) | 1420 |
| `params::Resolver` | contract-lower | Resolve qualified tokens, ambiguous short names and package-owned folds with ranges. | `contract/cli/src/forma_ops.rs` (373), `contract/cli/tests/it/forma_set_param.rs` (717) | 1090 |
| `ModuleSchema` | exact-module-schema | Use the vendored ms_materialize result directly as a leased schema for pinned and local declarations, including parsed node payloads. | `contract/cli/src/resolve.rs` (872) | 872 |
| `LayoutJob` | exact-layout | Solve lowered styles with leaf callbacks and lend the resulting fragment walk. | `contract/cli/src/bake/layout.rs` (632) | 632 |
| `Monospace` | exact-kernel-style | Measure a paragraph and runs for each offered axis. Need ks_monospace_measure. | `contract/cli/src/bake/layout.rs` (632) | 632 |
| `Directory` | exact-filesystem | Use the vendored directory operations and retain the handle, completion and release state for each bounded walk. | `contract/cli/src/workspace_policy.rs` (520) | 520 |
| `ThemeScope` | exact-kernel-style | Bind and restore a theme across child emission. Need ks_theme_bind. | `contract/cli/src/bake/tree.rs` (420) | 420 |
