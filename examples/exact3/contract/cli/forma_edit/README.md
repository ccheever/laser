# Forma edits and history

This group covers the five private binary modules and their assigned integration cases.
The public history functions live in the binary too. The Rust library has no path into
them. The target interface below includes crate-visible items. See coverage.csv for
which parts exist and evidence.json for what ran.

| Rust module | Rust item | K counterpart | State and release |
|---|---|---|---|
| forma_contract | ContractOp, Named | CliContractOp (34), optional file and op tuple | Edit store owns variant cells and ordered targets until commit or refusal. |
| | owned, owned_kept | cli_owned, cli_owned_kept | Session retains the last whole graph's file list. A scan owns directory requests and deduplication. |
| | split, string_literal | cli_split, cli_string_literal | Edit store owns disjoint op lists and literal bytes. |
| | inverse, restore, depth | cli_inverse, cli_restore, cli_depth | Edit owns original line ranges and newline flags. History retains a copied inverse. |
| | edit, file_of, files, plan | cli_edit, cli_file_of, cli_edit_files, cli_edit_plan | Edit owns pending overlays, ordered refusals, diff and inverses. Only publish changed files after compile approval or undo. |
| forma_param_lines | ParamLine, line_of | CliParamLine (38), cli_line_of | Request owns strings and ordered attribute pairs. |
| | add, remove | cli_param_add, cli_param_remove | Edit owns line selection and scratch until replacement succeeds. |
| forma_rows | AtRow, Refusal, From&lt;String&gt; | CliAtRow (41), CliRowRefusal (42), cli_row_refusal | Request owns row and digest. Refusal owns message and one-based location, default 1,1. |
| | paint_row, check, value_range | cli_paint_row, cli_row_check, cli_value_range | Borrow lowering IDs and syntax spans from pinned input. Return disposition and half-open replacement offsets. |
| | splice, style_row | cli_splice, cli_style_row | Edit owns digest check, duplicate detection, descending order and replacement. |
| forma_ops | parse_ops, optional, required | cli_parse_ops, cli_optional, cli_required | Request owns decoded fields. Edit owns operation order, default path selection and first error. |
| | params, param_names, param_values | cli_edit_params, cli_param_names, cli_param_values | App index owns identity and vocab. Transaction owns per-file spelling, range checks and ordered diagnostics. |
| | seen_files, files_json | cli_seen_files, cli_files_json | Snapshot owns digests. Request owns sorted result. |
| forma_history | edit_json, compare, revert_plan | cli_edit_json, cli_compare, cli_revert_plan | History owns ordered pairs, key union, edits, moved files, conflicts and delayed unsets. It borrows current versions. |

Use PLAN.md store v1. Stage the unchanged shared schema once before group bodies.
Queries use scalars and slices. Pure byte writers return length, -1 for short backing,
-2 for malformed input or -3 for overflow. Caller discards all unpublished scratch
on failure. No borrowed view survives the call. No shipping code changes here.

Run `./check.sh` in the lane environment or with the pinned tools, RUST_TREE,
LASER_CACHE_DIR and CARGO_TARGET_DIR set. Run `./check.sh bench` for paired
optimized samples of Contract literal escaping. Measure elapsed time for the same
batch and verify all bytes before timing. Record backing sizes and process memory.
