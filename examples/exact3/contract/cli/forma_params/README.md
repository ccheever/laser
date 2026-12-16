# Forma parameter index

The table specifies the interface. See coverage.csv for the operations actually
implemented. The app lease pins the graph, checked designs and spelling tables.
An answer borrows this generation, owns its temporary indexes and releases them
on success or refusal. Callers discard unpublished output after a failed call.
The CLI's shared.lsrk defines the named records. Indices and byte offsets
within a lease are u32. Missing IDs are 0xffffffff.

| Rust item | K counterpart | Owner |
|---|---|---|
| `forma_levels::HOPS` | `CLI_HOPS` | Read-only |
| `forma_levels::Step { level, name }` | `CliStep` | Param index |
| `forma_levels::Designs { file, app, packages, app_params, roles, lines, names }` | `CliDesigns` | Param index |
| `forma_levels::Names` | `CliNames` | Param index |
| `forma_levels::Designs<'a>::read` | `cli_designs_read` | Param index |
| `forma_levels::Designs<'a>::parsed` | `cli_designs_parsed` | Param index |
| `forma_levels::Designs<'a>::set` | `cli_designs_set` | Param index |
| `forma_levels::Designs<'a>::role` | `cli_designs_role` | Param index |
| `forma_levels::Designs<'a>::reference` | `cli_designs_reference` | Param index |
| `forma_levels::Designs<'a>::walk` | `cli_designs_walk` | Param index |
| `forma_levels::Designs<'a>::levels` | `cli_designs_levels` | Param index |
| `forma_levels::Designs<'a>::annotate` | `cli_designs_annotate` | Param index |
| `forma_levels::Designs<'a>::reaches` | `cli_designs_reaches` | Param index |
| `forma_levels::bare` | `cli_bare` | Param index |
| `forma_params::edit_design_token` | `cli_edit_design_token` | Param index |
| `forma_params::AppParams { tokens, library, identities, files, paths, failed, packages, inline, package_roots, shown_index }` | `CliAppParams` | Param index |
| `forma_params::ShownIndex` | `CliShownIndex` | Param index |
| `forma_params::std::fmt::Debug for ShownIndex` | `cli_shown_index_fmt_debug` | Param index |
| `forma_params::AppParams::folds` | `cli_app_params_folds` | Param index |
| `forma_params::AppParams::shown` | `cli_app_params_shown` | Param index |
| `forma_params::params_of` | `cli_params_of` | Param index |
| `forma_params::relocate` | `cli_relocate` | Param index |
| `forma_params::located` | `cli_located` | Param index |
| `forma_params::laid` | `cli_laid` | Param index |
| `forma_params::fold_with` | `cli_fold_with` | Param index |
| `forma_params::joined_all` | `cli_joined_all` | Param index |
| `forma_params::hide` | `cli_hide` | Param index |
| `forma_params::library` | `cli_library` | Param index |
| `forma_params::components` | `cli_components` | Param index |
| `forma_uses::names` | `cli_names` | Param index |
| `forma_uses::sites` | `cli_sites` | Param index |
| `forma_uses::aliases` | `cli_aliases` | Param index |
| `forma_uses::motion_sites` | `cli_motion_sites` | Param index |
| `forma_uses::shown` | `cli_shown` | Param index |
| `forma_uses::relative_files` | `cli_relative_files` | Param index |
| `forma_uses::icon_sites` | `cli_icon_sites` | Param index |
| `forma_uses::motion_instances` | `cli_motion_instances` | Param index |
| `forma_params::params_of_in` | `cli_params_of_in` | Param index borrows compile context |
| `forma_params::edit_design_token_in` | `cli_edit_design_token_in` | Edit attempt borrows compile context |

Graph owns documents and source identities. Locations supplies mapped spans.
The design walk owns first-match selection, conditional values and the hop
budget. The use query owns the value stack, local provenance, alias and slot
closure and site order. The edit operation owns restoration until publication.
The host performs file operations and invokes the caller's publish callback.

Entry points are `./check.sh` for comparison and `./check.sh bench`
for paired timing. The first Rust harness has 33 lines. Adapter pending.
