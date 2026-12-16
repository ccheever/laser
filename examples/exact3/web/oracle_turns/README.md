# oracle_turns (lead group)

The lead ports this group (GROUPS.tsv state `lead`, commit cabfd6eedb).
It owns the turn tests (turn.rs, turn-journey.rs, turn-correctness.rs)
and the test support they and 24 other web test files use
(support/core_engine.rs and its siblings).

| K | Ports |
| --- | --- |
| support.lsrk | script_bytes.rs: the inline script bodies of a document and `script_failures`' messages (Brotli stays with the host); collections.rs: `unpublished`, with Rust's `Path` equality by components, and `port`. |

`./check.sh` checks support.lsrk under Lean on native64 and wasm32, runs
support_tests.lsrk on the three native arms and on Wasm, and runs
oracle/differential.rs. That harness includes the pinned
script_bytes.rs and collections.rs unchanged and compares them with the K
on edge cases, the repository's HTML fixtures and 3,000 generated cases
per function. Seeded faults in oracle/check.py must be refused by the
tests or by the differential. Evidence is in evidence.json and coverage
in coverage.csv.

The turn tests drive exact-core-engine (another crate, partial at rung 2)
through support/core_engine.rs. They are not started.
