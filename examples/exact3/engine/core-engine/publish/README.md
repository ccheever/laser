# Publication group

This is the publish part of the [engine plan](../PLAN.md). The table
describes the target interface. [Coverage](coverage.csv) records the
implemented subset. Only set_row_pairs is externally public in these
six files. Publisher and its public methods are crate-internal.

| Rust item | K counterpart | Owner and transfer |
| --- | --- | --- |
| Publisher, new, session, set_generation | CePublisher, ce_publish_new, ce_publish_session, ce_publish_generation | One publisher per session, nonzero identity. Keep the sequence across generation changes. |
| based, acknowledge, refused | ce_publish_based, ce_publish_ack, ce_publish_reset | Publisher holds the last acknowledgement and at most one flight. A duplicate receipt leaves a newer flight alone. Refusal invalidates the base. |
| mark_input_stamp, forget_input_stamp, canonical_stamp | ce_publish_mark, ce_publish_forget, ce_publish_stamp | Development stamp belongs to the publisher. |
| Change (items, rows, removals, replaces) | ce_publish_encode | Projection lends preorder items and transfers keyed side rows, removals and pair hints. The revision owns copied children and UTF-8. |
| make, compared, change, empty_delta | ce_publish_make, ce_publish_compare, ce_publish_change, ce_publish_empty | Publisher chooses whole, diff, staged or forced empty. A failed encode cannot advance sequence. |
| fold_behind, snapshot | ce_publish_fold, ce_publish_drain | Publisher retains shown nodes, child lists, navigation entries and up to 64 unapplied deltas. A read drains them. |
| CoreEngine::set_row_pairs, virtualized_list_node_ids_with, attach_row_pairs | ce_set_row_pairs, ce_publish_parents, ce_publish_attach | View owns optional callback handle. The engine group's collector borrows old numbering and the matching row index. |
| settle | ce_settle, ce_acknowledge, ce_refuse | Check caller identity before session receipt. Clear matching command and dialog flights on refusal. Session owns epochs. |
| take_whole_revision, walk_native, delta, freeze_revision | ce_take_revision, ce_publish_walk, ce_publish_delta, ce_publish_freeze | Projection lends candidate state. Install numbers only on success. Session freezes reader. Input owns text and commands. |
| Seed, compare_publication | Rust oracle | Seeds instrument production code only in tests. The oracle compares revisions, tables and installed numbers. |
| kept_tests::{normal, seen, shown_agrees, settle, booted, first_difference, run, schedules, panic_text, Schedule} and generated, row_pairs | Rust oracle | Test schedules, fixtures and expected answers stay Rust. |

Use the pinned environment with RUST_TREE set to the Exact3 tree and
run ./check.sh here. Use ./check.sh bench for paired measurements.

## Receipt loan

Pass six u64 words in order. Session and generation identify the owner,
sequence is the last committed revision, then come the acknowledged
revision, optional flight, and development stamp. Revisions start at
one. A zero acknowledgement means the next revision must be whole.
ce_publish_ack returns 0 on acceptance, 1 for the wrong identity, 2
for bad ordering and 3 for the wrong loan size. A failure leaves every
word unchanged. A duplicate is accepted only for a nonzero base.

The small oracle compiles the exact acknowledge method from publisher.rs
against its live fields and replays the fixture's receipt sequence with
additional invalid and seeded inputs. This isolates the method and
excludes the engine. The larger Cargo oracle imports the unmodified
module and links the engine in a disposable checkout.

The first receipt gate uses 48 lines of Rust oracle, 97 lines of Python
runner and 64 lines of benchmark scaffolding. None count as K.
