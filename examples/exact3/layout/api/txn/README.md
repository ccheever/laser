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
