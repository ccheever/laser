# Window and eager-list test interface

This group owns six private Rust test modules. They export no public Rust
items. The reference owns each fixture, the original test driver and all
assertions. These are the production interfaces the tests exercise.

| Rust test module and entry | K counterpart used for replay | Owner and lifetime |
|---|---|---|
| revealed_tests, SizeIndex::window_led and Session::report_window | cp_window_cases_replay calls CpSizeIndex operations 33 and 34 | K owns index nodes and segment storage. Copy the ordered ranges before the next query. The windows group owns feedback, mounted rows and rollback. |
| work_tests, Session::action, report_window and list inspection | CpSession, CpSizeIndex and cp_lists_query | Session commits or abandons a turn. Index owns the journal and charges logical reads. Rust observes work and host allocations. |
| ordered_turns_tests, action_with and row changes | CpSession and CpSizeIndex | Session holds a candidate through cancellation. Rows and windows own ordering, limits and retired mounts. |
| page_tests, delivery and pagination | CpSession, cp_lists_query and CpSizeIndex | Data owns tickets and answer commitment. Windows owns follow-up publication. |
| streaming_tests, append, dirty renders and scroll follow | CpSession and CpSizeIndex | Session owns the live graph. Index owns measurements and anchors. Rust checks rendered rows and invalidations. |
| hello/eager_lists, admit and admit_linked | cp_lists_query operation 9 and cp_lists_inspect | The lists group owns ordered reason and site decisions. The oracle lends plan facts for one call and retains the original admission assertions. |

Only the checks reached by a fixture can support its row. The intended
interfaces above include pending producers. See coverage.csv and NOTES.md
for the actual boundary. There is no new production fragment in this group.

Run `./check.sh` with RUST_TREE pointing at the pinned workspace and
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR set.
The planned baseline is repeated compact window queries over a measured
zero-height gap. Compare release builds on identical inputs, checking every
band and segment. Report elapsed time and peak process RSS for alternating
pairs, including startup, separately from compilation.
