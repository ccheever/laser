# Incremental grid patch

This directory owns the solver behind the private simple grid repair
entry point. [Coverage](coverage.csv) records which parts of the
following interface have evidence.

| Rust entry or value | K counterpart | Responsibility |
|---|---|---|
| ItemCell, parse_dense_span, place_items | GdCell, gd_patch_span, gd_patch_place | K chooses rows, columns, the maximum row and clean column samples. |
| check_auto_min_bound, verify_columns | gd_patch_bound, gd_patch_columns | K verifies auto minimums and reconstructed column widths. The layout API supplies intrinsic data. |
| try_patch_prev_grid, try_patch_prev_grid_inner | gd_try_patch_prev_grid, gd_patch_begin | K admits the previous snapshot, chooses a strategy and decides whether to roll back. |
| patch_single_sparse_row | gd_patch_sparse | K chooses the affected row, proofs, height change and suffix shift. |
| patch_in_place_multi | gd_patch_multi | K verifies each containing row and chooses replacement children. |
| rect_fits_in_box, solver_for | gd_patch_contains, gd_patch_solver | K checks overflow and chooses the child solver. |
| PatchEnv, col_area_x, item_eligible, expected_offset | gd_patch_area, gd_patch_eligible, gd_patch_offset | K validates the item and computes its aligned position. |
| recover_col_w, recover_row_h, recover_row_y | gd_patch_width, gd_patch_height, gd_patch_y | K reconstructs the old geometry from borrowed API values. |
| measure_natural_height, finalize_item, record_child_obs | gd_patch_measure, gd_patch_finalize, gd_patch_observe | K requests measurements, transfer or release, and observation publication. |

The immutable previous fragment belongs to the layout API. The patch
trial owns its scratch cells, occupancy and dirty set. It edits a private
child list. Each retained child must transfer once or be released.
The caller lends typed tree, fragment, memo and observation storage.
A decline must restore the caller's observation mark. No new exchange
record is required. The enclosing simple solver consumes GdColdResult.

Run `./check.sh` in this directory to build the Lean release library,
capture the four cases in incremental_patch.rs and seeded edge inputs,
compare native, sanitizer, Pilot and Wasm, and check the fixed mutations.
Use `./check.sh replay` for only the committed vectors and private tests.
A test case that never enters the patcher contributes no placement row.
The crate check exercises the whole test file.

The [transaction fixture](oracle/transactions.rs) registers the built-in
block solver. It mixes automatic and fixed child heights so that saved
spaces retain enough information to recover some rows. The four original
tests alone exercised five helper calls and no successful patch. An
additional 84 transactions give 41 successes, 43 declines and 84
rollbacks. The standalone native comparison checks the ordered decisions
and layout snapshots against the pin. It fails if a successful repair
silently falls back to a full solve.
