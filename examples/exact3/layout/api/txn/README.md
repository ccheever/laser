# Layout transactions

This group owns the journal and incremental policy in Exact3 LLP 1190 and 1186.
The table is the target interface. See coverage.csv for implemented portions.
Names in the job rows use the prefix `la_layout_job_`. The shared join order is in
../PLAN.md. Only SOURCES goes into the combined build.

| Rust public surface | K counterpart | Owner and transfer |
|---|---|---|
| RevalidationResult, Default, Debug | LaRevalidationResult, la_txn_result | Validation produces ordered receipt and retired spans, full_roots, short_circuits, nodes_revalidated, spent, child_questions and measured_leaf_questions. Caller owns completed spans and formatting. |
| ChildAnswers, ChildResume, CompletedChildren, SavedChildren | observe group exports | Reexports only. Observe owns holds and cursors. |
| LayoutJob::intern_calc, intern_calc_value | intern_calc, intern_calc_value | Lengths owns the table. Transaction chooses bitwise reuse and restores the initial length. |
| begin_txn | begin_txn | Jobs cancels work. Journal saves initial slot and calculation counts. Tree alone advances turns. |
| txn_insert, txn_insert_shared | txn_insert, txn_insert_shared | Tree owns slots and style handles. Journal records growth, recycled generations, parent epoch and dirty keys. |
| txn_set_style, txn_set_shared_style | txn_set_style, txn_set_shared_style | Tree classifies the change. Journal holds old fields and schedules node, parent and placement owner. |
| txn_set_leaf | txn_set_leaf | Tree owns measured source. Job drops memos. Transaction handles membership and contract invalidation. |
| txn_set_text_style, txn_set_paragraph_limit, txn_set_text | txn_set_text_style, txn_set_paragraph_limit, txn_set_text | Tree owns interned fields and local epoch. Journal restores snapshots in reverse order. |
| txn_reparent | txn_reparent | Journal owns both parent epochs and old position. Tree detaches and attaches. |
| txn_remove_begin, txn_remove_step | txn_remove_begin, txn_remove_step | Transaction owns pending removal and its observation and root holds until journal transfer. Tree orphans children in batches. |
| mark_dirty, accepted_fragment | mark_dirty, accepted_fragment | Transaction deduplicates dirties. Observation lends the accepted fragment. |
| txn_revalidate_roots | txn_revalidate_roots | Transaction orders the depth heap, issues isolated questions to jobs and requests scene diffs. It stages answered holds until installation or release. |
| commit_txn, rollback_txn | commit_txn, rollback_txn | One end cursor charges the supplied LaBudget. Commit retires saved state. Rollback returns saved state, releases displaced holds and reports the original journal length. |
| common::registry, Fixed::step, common::run | la_txn_registry, la_txn_fixed, la_txn_run | Product owns registry and start/step/release driver. Host prints output. |
| no_leaf, seeded_leaf_storage, with_leaf main | la_txn_no_leaf, la_txn_seeded_leaf_storage, la_txn_with_leaf | Each product owns its tree. The seed keeps a separate measured source. |
| paid_by_use, style_forms | oracle product and style cases | Original tests own assertions. Harness owns compilation and symbol inspection. |

Run `./check.sh` with the environment from ../../../PORTING.md and RUST_TREE
pointing at the reference. Build outputs go under CARGO_TARGET_DIR. The oracle
and adapter are scaffolding and do not count as ported code.

## Implemented handoffs

The table above describes the surface being replaced. The scope of the
current integration is narrower. K owns tree-only journal operations,
including generation checks, dirty order, heap snapshots, bounded
child restoration, credit and revalidation queueing. The caller lends
the words. K chooses the contents, ownership transfers, growth refusals
and retirement order. In the integrated Rust suites the adapter replaces
heap ordering, insertion classification, style targets, frame selection,
several revalidation predicates and the end scheduler. The combined
adapter uses K job scheduling, observation replacement, reference requests
and parent comparisons. Rust still owns solver objects, cache and
publication effects, typed undo values and the actual tree in those suites.
The independent K replay uses the K tree.

| Entry | Protocol |
|---|---|
| la_layout_job_begin_txn | Start after cancelling the prior work. Supply 16 u64 words per journal row, plus a dirty set in insertion order. A pending removal holds its row through the last child batch. |
| la_txn_validate_step, la_txn_validate_resume | Supply interned root projections, observed keys, mark and heap loans. The cursor returns yield, root, boundary, closed, grow or refusal. Return the parent on escalation. Close and reclaim marks even after cancellation. |
| la_txn_run_isolated, la_txn_step_until_answer | Hand back the requested ask or frame result with its charges. Jobs still owns cache, shape and frame objects. The cursor tracks pending asks, saved-frame priority, depth, serial and refusal. |
| la_txn_answer, la_txn_diff_done | Supply a comparison or refusal per answer. Stage the resulting receipt token. The owner must publish the staged holds or acknowledge each release. |
| la_txn_save_hold, la_txn_restore_patched | Save once. Each observation ID identifies a retained 74-word row. Root and patch values retain graph IDs. Restore live counts in groups of 64 and preserve the completed prefix on retry. |
| la_txn_retire_layout, la_txn_retire_one | Retain a graph root through a LIFO walk. Supply immutable list loans, a live patch projection and space for retired key and index pairs. Report false abandons the walk and drops its hold. |
| la_txn_save_observation, la_txn_finish_observation | Save the old row once and stage graph holds. Commit drops the saved row. Rollback drops its replacement and transfers the saved row back, including an absent entry. |
| la_txn_poll_tree | Drive a tree-only journal to yield or completion. Non-tree holds require separate job effects. The adapter drives those via la_txn_end_poll and la_txn_wide_credit. |
| la_txn_run | Start a one-frame job through the K registry. Run its fixed or measured frame, diff with an empty scene, record the observation and hand the accepted job to the release owner. Arbitrary solver objects still need a job bridge. |

## Running the experiment

Use the pinned compiler, checker and Cargo environment from PORTING.md.
Set RUST_TREE to the disposable pin. The lane setup supplies that path
and KPORT pin files. Outside a lane, supply EXACT3_PIN and COMPILER_PIN
for trees without git metadata. Run commands here.

* `./check.sh build` verifies and builds both K targets without Rust.
* `./check.sh` also compares Rust vectors, runs the three-arm and Wasm
  replays, inspects release products, runs the mutation sample and
  executes the adapted Rust suites. It writes evidence.json.
* `./check.sh audit` runs the deterministic kmutate sample separately.
  Optionally append a production filename to inspect that file only.
* `./check.sh replay` exercises the committed tree, root and product
  vectors without recapturing Rust output.
* `./check.sh bench` prints the paired heap benchmark. The initial
  baseline is in oracle/bench.csv.

Only the eleven entries in SOURCES ship in the lead's join (1,416 K lines).
The local scaffolding has 619 K test lines, 107 Rust harness and benchmark
lines, 82 Rust adapter lines, 155 Python adapter lines, 411 other Python
lines, 17 C lines, 14 JavaScript lines and 11 shell lines. Counts include
blanks and comments. They exclude generated bindings, upstream adapter
helpers and committed vectors. The local scripts reuse the lead's workspace
mirror, lengths capture, tree admission bridge, jobs scheduler and observation wire code from the same checkout.
