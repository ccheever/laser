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

## Trial and ownership

The caller supplies 192 signed words (1,536 bytes) to one invocation
of [gd_patch_begin](columns.lsrk). K writes the dirty set, column
categories, recovered bases, row indices, extrema, baseline flags,
proof and charge. The [step](step.lsrk) accepts only the outstanding
operation. A different reply clears the continuation. Reusing this
storage requires a fresh begin. The ABI is internal. The caller cannot
change the placement words or continuation between replies.

| Operation | Host response requested by K |
|---|---|
| 1 | Packed cells and clean samples from gd_patch_place |
| 2–4 | Recovered column widths or final track sizes |
| 5–8 | Intrinsic bounds, clean width witnesses or corrected offsets |
| 9–11 | Natural height proof, dirty item and next clean item |
| 12–15 | Row track, sibling geometry or adjacent rows |
| 16–18 | Natural measurements and shifted overflow |
| 19–21 | Replace, shift the suffix and report new baseline inputs |
| 22–26 | Multi-row recovery, automatic row witnesses and replacement |
| 0, 31 | Abandon the draft or transfer the completed child list |

The adapter reads style and constraint facts, resolves lengths, calls
the layout solvers and applies K requests to a cloned list. SavedChildren
owns up to 32 API references. Hold protects the fragment during final
geometry and relative offset resolution. A replaced child transfers
to the list before its local reference is released. A failure drops
the remaining holds, discards the private list and restores the
observation mark. Rejection after a speculative observation is covered
by that same mark.

[The trace recorder](oracle/traces.py) records one native sequence per
request pattern and final decision. The expected publication bits
come from Rust. The intermediate host replies and requests come from
the native adapter. These traces check consistency across builds.
Only the separate comparison of outcomes and snapshots establishes
agreement with Rust. The private checks also exercise rejection at
the maximum supported count, an expired reply, a one-unit width
difference, a missing witness and a negative shift at the last child.
The Wasm test stack is 256 KiB for the maximum placement fixture.

Use `./check.sh compare` for the isolated native transaction check.
Use `./check.sh bench` for the paired section measurements. At the
crate root `./check.sh joined-bench` runs the same edits with every
landed adapter.
