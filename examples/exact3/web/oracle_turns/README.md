# oracle_turns (lead group)

The lead ports this group (GROUPS.tsv state `lead`, commit cabfd6eedb).
It owns the turn tests (turn.rs, turn-journey.rs, turn-correctness.rs)
and the test support they and 24 other web test files use
(support/core_engine.rs and its siblings).

| K | Ports |
| --- | --- |
| support.lsrk | script_bytes.rs: the inline script bodies of a document and `script_failures`' messages (Brotli stays with the host); collections.rs: `unpublished`, with Rust's `Path` equality by components, and `port`. |
| sensitive.lsrk | routes.rs `sensitive` (with `prop` and `ops`): password types and credential, payment and one-time autocomplete tokens over shared/plan_view.lsrk's tables, and kept_controls' any-node guard. |
| kept.lsrk | routes.rs `visit_frame` and `kept_controls`: the visit-owned editors a history step restores, each with its slot and stack region. It also reads each slot's owner arm and the router slot. |
| fixture_text.lsrk | turn-correctness.rs's fixture text: the member selector source, `replace_fixture` and the stack, window and gate rewrites, and the two reader-script measures (distinct narrow gates, gate references). |

`./check.sh` checks each K file under Lean on native64 and wasm32, runs
its tests on the three native arms and on Wasm, and runs a differential.
oracle/differential.rs includes the pinned script_bytes.rs and
collections.rs unchanged. It compares them with the K on edge cases, the
repository's HTML fixtures and 3,000 generated cases per function.
oracle/plans.rs cuts routes.rs from `type KeptRow` to the end of
`kept_controls` verbatim. It compiles every route, app and corpus
contract with the unmodified contract compiler, plus about 2,000 variants
that add `type` and `autocomplete` attributes to their inputs. On each
plan it compares every node, every slot's visit frame and the kept
controls with the K. It also asserts routes.rs's
tabs_own_editors_follow_plan_eligibility counts on the K. The plan tables
come from shared/adapter/plan_view.rs. oracle/text.rs cuts
turn-correctness.rs from `fn distinct_narrow_gates` to its end verbatim.
The one change makes the covered-gates `include_str!` path absolute. It
compares those functions with the K on every fixture and route contract,
12,000 generated sources (CRLF lines, non-ASCII text, repeated snippets),
20,000 replacements and 20,000 reader scripts, with Rust panics as
verdicts. Seeded faults in oracle/check.py
must be refused by the tests or by a differential. Evidence is in
evidence.json and coverage in coverage.csv.

The turn tests drive exact-core-engine (another crate, partial at rung 2)
through support/core_engine.rs. They are not started.
