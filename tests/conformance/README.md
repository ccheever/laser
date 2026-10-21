# Conformance fixtures

[observed] `cargo test -p laser-cli --test conformance -- --nocapture` discovers
all `.lsr` fixtures under this directory. `laser --list-fixtures` returns one
JSON query record with the area/name/mode/expect inventory and aggregate counts.
An optional directory argument lists another fixture directory.

Every fixture begins with `//! mode:`, repeatable `//! expect:`, and `//! note:`.
Only error expectations may repeat. `error CODE@line:col` checks one-based
Unicode scalar coordinates. Error expectations are a multiset: missing,
extra, and repeated independent error diagnostics are checked. Warnings do
not satisfy an error expectation. Usage exit 2 never satisfies an error fixture.

For `run` and `test`, the sibling `.expected.jsonl` is compared as ordered
JSON records, with object key order ignored. Normalization recursively erases
only `revision` and `elapsed_ms`. Other fields and events must agree exactly.
Fixtures in `determinism` also run a second time and compare raw stdout and
exit status byte for byte. The runner collects failures before asserting.

[observed] All 59 language fixtures are `//! status: unverified`: the parser,
sema, and evaluator are `todo!()` in the initial lane worktree. These are
reported separately and never counted as passed. Headers and golden JSON are
validated by the CLI tests even while execution is unverified. The synthetic
runner tests execute passing and failing fixtures, including an actual process,
so a completely unverified corpus is not evidence of language conformance.

[inferred] The initial runtime goldens specify terminal results and a few
independent observations. They are deliberately unfinished trace oracles:
trace-site IDs, resource/task IDs, enforcement records, and exact event fields
need reconciliation with lane 3 before removing `status: unverified`.
Do not replace them automatically with current output. Retain the independent
assertions and hand-computed observations when completing the goldens.

The acceptance items of LLP 0007 covered here are:

| Items | Fixtures |
| --- | --- |
| 3–4 | `items/first_program`, `independent_errors`, `unsupported_trait` |
| 5–6 | `effects/*`, `capabilities/*` |
| 7–8 | `async/*`, test fixtures using `Caps.fake()` |
| 9 | `types/inout_visible`, `forms/*` |
| 10 | `views/*` |
| 11–12 | `regions/*`, `resources/*` |
| 13 | `traps/access_*`, `iteration_*` |
| 14 | `holes/*` |
| 15 | `listeners/registration_order`, `close_during_delivery`, `late_completion` |
| 16 | `retention/*`, paired session census scripts |
| 17 | `traps/partial_mutation`, paired session script |
| 18 | `determinism/*` |
| 19 | `listeners/generation_fence`, `wrong_order`, subscription example tests |

[observed] The independent mutation oracle compares
`determinism/mutator_real.expected.jsonl` with the no-op counterexample's
expected trace; the Rust comparator test must reject the difference in
post-state output although both mutators return unit.

[inferred] `.session.jsonl` files are separate, unverified protocol scripts,
not ordinary `run` goldens. The automatic `.lsr` runner does not execute them.
The session API has not landed. Script assumption: `retention {root:"last"}`
inspects the last eval's result; retention without a root includes the census.
Lane 3 must settle these selectors and concrete responses. A root walk alone
cannot certify an orphan cycle was reclaimed. Inspect `orphaned_cycles` and
`truncated`, and require the post-drain baseline, before accepting item 16.
