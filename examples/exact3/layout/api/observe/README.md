# Incremental observations

This group implements the five files under `incremental/` assigned to observe in
[PLAN.md](../PLAN.md). The [coverage ledger](coverage.csv) lists four complete files and one partial file at rung 3. The group joins after core, tree, graph and scene. [SOURCES](SOURCES)
sets the production order. See [NOTES.md](NOTES.md) for the row layout,
action codes and commit protocol.

| Rust item | Laser K counterpart | State and responsibility |
|---|---|---|
| ChildResume (tree, arena, node, children, first, end) | LaChildResume | Job lends current tree and arena, solver takes the resulting child list and range. |
| CompletedChildren, keep | LaCompletedChildren, la_completed_children_keep | Solver elects to keep. Job owns the mark, which borrows its fragment. |
| ChildAnswers, StepContext::previous_child | LaChildAnswers, la_step_context_previous_child | Solver borrows accepted answers from the same parent run. |
| SavedChildren, placements | LaSavedChildren, la_obs_begin, la_obs_poll, la_saved_children_placements | Frame stores a cursor and owns a provisional list until completion or cancellation. |
| Bookmark (fragment, serial, overlays), new, changed, dirty_range | LaBookmark, la_bookmark_new, la_obs_range, la_bookmark_changed, la_bookmark_dirty_range | Job owns range and ordered overlay indices separately. |
| Bookmarks, get, get_mut, keep, overlay, remove, clear, is_empty | LaBookmarks, la_obs_find, la_obs_put, la_obs_erase, la_bookmarks_* | Per-job directory and deferred retirement. |
| ActiveFrame::finished_children, JobState::enter, abandoned | la_active_frame_finished_children, la_job_state_enter, la_job_state_abandoned | Job owns the work stack and acts on K decisions. |
| LayoutJob::asked_by_accepted_layout, isolates, forget_parent_run, changed_leaf_membership, child_changed | la_layout_job_asked_by_accepted_layout, la_layout_job_isolates, la_layout_job_forget_parent_run, la_layout_job_changed_leaf_membership, la_layout_job_child_changed | Cursor borrows tree and graph by key at each step. Txn owns undo and dirty marks. |
| ObservedAnswer (Layout, Measure, Intrinsic), IntrinsicAnswer, retain, release | LaObservedAnswer, LaIntrinsicAnswer, la_observed_answer_retain, la_observed_answer_release | A box question owns one space and one fragment. Intrinsic values live in the row. |
| ObservedNode and its fields, clone_retaining, clear_questions, end_run, release_all | LaObservedNode, la_observed_node_* | Cache owns the active row. Undo owns a retained copy with pending matches reset. Accepted fragment is a separate hold. |
| parent_summary_eq | la_parent_summary_eq | Compare immutable projections and ordered out-of-flow values. |
| LayoutJob::record_observation, record_observation_inner | la_layout_job_record_observation, la_layout_job_record_observation_inner | K stages row, serial, journal and ordered ownership changes. Graph owns the referenced objects. |
| LayoutJob::state_text | la_layout_job_state_text, la_obs_state_plan | Debug caller owns output. Job lends sorted table inputs, transaction, tree, work and arena counts. |
| LayoutJob::accepted_child_layout, compare_observations | la_layout_job_accepted_child_layout, la_layout_job_compare_observations | Borrow accepted ID. Drive isolated comparisons and give back fresh layout holds. |
| LayoutJob::unfinished, finished!, in_turn! | la_layout_job_unfinished, la_finished, la_in_turn | Development guard reads transaction and work flags. Job supplies the call name and raises a failed assertion. |

## Runtime boundary

K owns the six-question row, lifetimes, journal decisions, bookmark
directory, overlay order, resume and comparison cursors, checkpoint
decisions, guard priority and diagnostic assembly. Caller-owned buffers
hold these values across calls. The Rust adapter translates typed values
and executes requests against the existing cache, arena, transaction,
list, tree and solver services. It supplies Debug text for foreign values,
raises debug assertions and materializes a borrowed BTreeSet only for
the Rust cold solver interface. This projection keeps children.rs
partial. The adapter and the lead session use K radix trees for live
bookmarks and overlays. K orders the keys used for the borrowed view.
It keeps full-width child indices, including the largest usize, distinct
from u32 loan offsets.
A separate test uses the joined K producers. The Rust suites still use
the Rust scheduler.

The seven production files total 1,313 K lines. Scaffolding is separate.
The ten adapter sources in oracle/adapter total 734 lines including the
installer. The remaining 33 direct source files in oracle total 2,124
lines, plus twelve lines in check.sh. Counts exclude vectors, sweep logs,
generated bindings and build output.

## Reproduce

Use the pinned environment with LASER, LASER_LEAN_CHECK, K_PIN (or
LASER_PIN), EXACT3_PIN and RUST_TREE. The full and benchmark commands
also accept EXACT3_BASE as the reference when RUST_TREE is unset.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to keep output in designated
scratch directories. Without them the check creates temporary storage.
Use the reference's Rust toolchain and offline Cargo cache, Python 3,
Node, a C compiler and the Wasm linker.

* `./check.sh` runs the full gate. It prints the location of fresh evidence
  under `$CARGO_TARGET_DIR/observe/evidence.json`. The tracked snapshot
  is updated separately after comparing a successful run. When the
  lead removes the snapshot in a disposable copy under its build
  directory, the check also creates the missing report there.
  It first builds without Rust. It links an unmodified exact-layout
  for a public probe, runs the two stock suites and instruments a
  separate scratch copy to observe private calls. It checks committed
  vectors, runs all three K test arms, executes the Wasm replay, rejects
  seeded faults and exercises real K producers. An extra instrumented
  build runs the replay and fails on any unentered production function.
  The regular test arms and integration library use uninstrumented code. The final pass replaces
  the assigned methods and runs the unchanged layout and grid tests
  before adding eight private probes. The gate compares all staged graph
  effects with the original arena calls in order. An independent Rust
  client exercises every binding used by the adapter, then repeats the
  run once per binding with that entry returning early. Every bypass
  must fail a client assertion. Test sources stay untouched.
* `./check.sh build` verifies and builds both production targets without
  a Rust checkout. `./check.sh replay` runs the committed vectors on
  optimized native, native with sanitizers, and Pilot.
* `./check.sh bench` prints paired optimized samples for development
  entry classification. See [research.md](research.md) for limits.
* `OBS_API="$PWD/.." kmutate unfinished.lsrk --root . --run 'ulimit -t 20; ./check.sh replay'`
  repeats one exploratory sweep. Substitute any path from SOURCES.
  `python3 oracle/recheck.py` reapplies the recorded survivors, trying
  all matching columns, and writes observe/rechecked.json under
  CARGO_TARGET_DIR. The equivalent cases are in mutation-survivors.tsv.

For a separate seeded stress test of the runtime index, run the following
from the group after `./check.sh build` with CARGO_TARGET_DIR set.
The client compares one million operations and ordered lower bounds with
a Rust BTreeMap. It requires rustc and no Exact3 source.

```sh
out="$CARGO_TARGET_DIR/observe"
cp oracle/radix.rs "$out/radix.rs"
rustc --edition=2024 -O "$out/radix.rs" -Lnative="$out" -lstatic=observe -o "$out/radix"
"$out/radix"
```
