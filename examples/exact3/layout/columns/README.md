# Multi-column solver

Experimental port of exact-layout-columns at fa6a2bcc. The interface below
is the implementation plan. See coverage.csv for what is exercised.

| Rust surface | K counterpart | State and transfer |
|---|---|---|
| register_columns | lc_register_columns | The caller owns SolverRegistry and installs the selected factory in its columns slot. |
| columns_factory | lc_columns_factory | K selects intrinsic, measure or layout, initializes one private frame per question. The job owns the frame until finish or cancellation. |
| fitted_button | lc_fitted_button | K selects fit admission for a definite inline offer without a fixed size, otherwise the ordinary factory. |
| SolverFrame::step for Columns | lc_step | K owns credit checks, phase, row, segments, tracks, cuts, balancing probes, anchors, positioned work, child and record publication. Block, tree and graph services answer requests. |
| SolverFrame::step for Intrinsic | lc_intrinsic_step | K owns the charged child cursor, request and size calculation. The job transfers the child answer. |
| Drop for Columns | lc_drop | K orders release of outstanding holds and an unpublished root. Finish transfers one root hold to the job. |

The modules below are private to the crate. Their visible items share the
same frame lifetime.

| Rust module items | K counterpart | Owner |
|---|---|---|
| Gap::new, sum and Tracks::new, offset | lc_gap, lc_gap_sum, lc_tracks, lc_offset | Immutable terms from layout and track geometry in the frame |
| intrinsic::Intrinsic::new | lc_columns_factory | Frame |
| balance::MAX_PASSES, Balancer::new, start, step | LC_PASSES, lc_balance_begin, lc_balance_start, lc_balance_step | Row owns runs and each probe's current continuation |
| cut::MAX_DEPTH, Break, Resume, Column, CutPurpose, column_in, tallest_unbreakable, monolithic, union | LC_DEPTH, LcBreak, LcResume, LcColumn, purpose tag, lc_column_in, lc_tallest, lc_monolithic, lc_union | Cut owns temporary candidates, traversal stack and newly inserted pieces until release |
| Column::release | lc_release | Each inserted fragment loses its temporary hold once |
| Resume::to_bytes, from_bytes, moved, moved_from, start, segment | lc_encode, lc_decode, lc_moved, lc_moved_from, LcResume.start, lc_segment | Row owns open indices, record owns serialized continuations |
| cut::edges::{edge_break, following_margin}, leading::{leaf, split} | lc_edge_break, lc_following_margin, lc_leaf, lc_split | Borrow the content tree |
| cut::scope::Pieces and Cutter methods, parallel_items, check_parallel_edges | lc_crossing and lc_check_* predicates, lc_parallel_items, lc_parallel_edges | Cut owns scan flags and refusal |
| record::Retained::{new, prefix_column, converge, column, tail, prefix_done} | lc_retained, lc_prefix, lc_converge, lc_take_back and frame cursors | Frame borrows the old record and stages its replacement |
| positioned_flow::{can_place, aligned_leaf}, Columns::positioned_in_flow | lc_can_place, lc_aligned_leaf, lc_positioned_in_flow | Frame holds replacements and ordered placements |
| scope::{column_item, fragment_child, nested_positioned_height, column_baseline} | lc_column_item, lc_fragment_child, lc_nested_positioned_height, lc_column_baseline | Borrow tree and placed columns |

The graph owns fragment IDs, tokens, lines and retained records. Copying an
ID has no effect on reference counts. A successful placement takes a hold
before releasing the cut. Unpublished frame storage is discarded on trap.
See [LLP 0042](../../../../llp/0042-parallel-exact3-port.research.md#what-k-can-own-today)
and the [layout contract](../api/PLAN.md).

Run ./check.sh from this directory and ./check.sh bench for paired timings.
Scaffolding at interface freeze is zero lines.
