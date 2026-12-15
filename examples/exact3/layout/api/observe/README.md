# Incremental observations

This group implements the five files under `incremental/` assigned to observe in
[PLAN.md](../PLAN.md). The interface below is the implementation plan. See
[coverage.csv](coverage.csv) for what has passed. Only this directory joins
after graph, tree and scene. Production paths are in SOURCES.

| Rust item | Laser K counterpart | State and responsibility |
|---|---|---|
| ChildResume (tree, arena, node, children, first, end) | LaChildResume | Job lends current tree and arena, solver takes the resulting child list and range. |
| CompletedChildren, keep | LaCompletedChildren, la_completed_children_keep | Solver elects to keep. Job owns the mark, which borrows its fragment. |
| ChildAnswers, StepContext::previous_child | LaChildAnswers, la_step_context_previous_child | Solver borrows accepted answers from the same parent run. |
| SavedChildren, placements | LaSavedChildren, la_saved_children_placements | Frame stores a cursor and owns a provisional list until completion or cancellation. |
| Bookmark (fragment, serial, overlays), new, changed, dirty_range | LaBookmark, la_bookmark_new, la_bookmark_changed, la_bookmark_dirty_range | Job owns range and ordered overlay indices separately. |
| Bookmarks, get, get_mut, keep, overlay, remove, clear, is_empty | LaBookmarks, la_bookmarks_* | Per-job directory and deferred retirement. |
| ActiveFrame::finished_children, JobState::enter, abandoned | la_active_frame_finished_children, la_job_state_enter, la_job_state_abandoned | Job owns the work stack and acts on K decisions. |
| LayoutJob::asked_by_accepted_layout, isolates, forget_parent_run, changed_leaf_membership, child_changed | la_layout_job_asked_by_accepted_layout, la_layout_job_isolates, la_layout_job_forget_parent_run, la_layout_job_changed_leaf_membership, la_layout_job_child_changed | Cursor borrows tree and graph by key at each step. Txn owns undo and dirty marks. |
| ObservedAnswer (Layout, Measure, Intrinsic), IntrinsicAnswer, retain, release | LaObservedAnswer, LaIntrinsicAnswer, la_observed_answer_retain, la_observed_answer_release | A box question owns one space and one fragment. Intrinsic values live in the row. |
| ObservedNode and its fields, clone_retaining, clear_questions, end_run, release_all | LaObservedNode, la_observed_node_* | Cache owns the active row. Undo owns a retained copy with pending matches reset. Accepted fragment is a separate hold. |
| parent_summary_eq | la_parent_summary_eq | Compare immutable projections and ordered out-of-flow values. |
| LayoutJob::record_observation, record_observation_inner | la_layout_job_record_observation, la_layout_job_record_observation_inner | K stages row, serial, journal and ordered ownership changes. Graph owns the referenced objects. |
| LayoutJob::state_text | la_layout_job_state_text | Debug caller owns output. Job lends sorted table inputs, transaction, tree, work and arena counts. |
| LayoutJob::accepted_child_layout, compare_observations | la_layout_job_accepted_child_layout, la_layout_job_compare_observations | Borrow accepted ID. Drive isolated comparisons and give back fresh layout holds. |
| LayoutJob::unfinished, finished!, in_turn! | la_layout_job_unfinished, la_finished, la_in_turn | Development guard reads transaction and work flags. Job supplies the call name and raises a failed assertion. |

Use `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE set. `./check.sh build` needs no Rust tree. The planned benchmark
is development entry classification across all flag combinations, alternating
optimized Rust and K, reporting elapsed time per batch and memory without a
performance gate.

The check uses a scratch workspace with pinned versions and byte-for-byte
test files. It builds a separate generated rlib for safe calls so the Rust
crate retains its unsafe-code prohibition. Development assertions call K
through the generated library. The pinned method is also compiled under
oracle/entry.rs with minimal projections to reach every legal flag pattern.
Use `OBS_API=$PWD/.. kmutate unfinished.lsrk --root . --run './check.sh replay'`
from this directory to repeat the mutation sweep. The compiler and reference
pins are read from KPORT. See research.md for measurement limits.
