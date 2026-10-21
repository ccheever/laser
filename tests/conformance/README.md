# Conformance fixtures

[observed] `cargo test -p laser-cli --test conformance -- --nocapture` executes
all 59 `.lsr` fixtures under this directory: 59 verified passing, zero unverified,
zero verified failures. Unverified fixtures execute and their full mismatches
are printed together at the end. They never count as verified passes.
`laser --list-fixtures` returns the area/name/mode/expect inventory and counts.

Every fixture begins with `//! mode:`, repeatable `//! expect:`, and `//! note:`.
Only error expectations may repeat. `error CODE@line:col` checks one-based
Unicode scalar coordinates. Errors are a multiset: missing, extra and repeated
diagnostics are checked. Position-constrained expectations match first.
Warnings cannot satisfy an error expectation; usage exit 2 cannot satisfy one.
`failed` requires exit 1 and a failed run/test result. The orphan-cycle goldens
also pin the census fields and failure message; a census record alone cannot
satisfy the terminal-result expectation.

For `run` and `test`, the sibling `.expected.jsonl` compares all ordered records,
ignoring object key order and only top-level `revision` and `elapsed_ms`.
Nested application fields with those names remain significant. The process
runner invokes each fixture by basename from its containing directory, keeping
source spans independent of the checkout path. Every runtime golden must agree
with its own `expect:` header, even when the fixture is unverified.
Fixtures in `determinism` also replay raw stdout and exit status byte for byte.

[observed] Completed goldens include enforcement records, full Pilot traces,
runtime diagnostics, terminal results and test summaries. Each verified runtime
fixture names the records inspected in its note. Assertions remain independent
of the implementation: for example, the mutator's print digest must be SHA-256
of `1`, while its no-op counterexample prints the digest of `0`. The comparator
regression rejects that difference although both functions return unit. The
seeded reversed-listener fixture prints B then A and must fail its assertion.

[observed] `views/unsupported_analysis` now verifies both required diagnostics.
`holes/reached` checks its incomplete closure before execution: its result earns
no task, effect or retention trace. Other clean test closures still execute when
unrelated source items have errors.

[observed] The 41 runtime goldens across this corpus and the subscription
negatives were reverified after the Pilot reconciliation. Notes identify the
records inspected, including root-resource close and the final census. Fatal
traps skip root close. Cancellation is delivered at the parked await; the
child's returned `Err(Cancelled)` is inside a successful join result.

[observed] Retention goldens pin `reachable`, `orphan_cycles`, `orphan_objects`,
`pending_ops`, `pending_retained` and named roots. `break_cycle` drains to zero
reachable objects and zero orphan cycles. `detach` measures 2 reachable at
baseline, 7 attached, 4 after detachment with the client still live, 2 after its
block, and 0 after runner drain, with zero orphan cycles throughout.
`orphan_cycle` has zero reachable objects but one orphan cycle containing an
object, a captured local and a closure; the census makes the run fail.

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

[observed] `.session.jsonl` files remain separate, unverified protocol scripts.
The CLI session integration suite exercises the implemented API with explicit
named roots and generation-qualified observations. The partial-mutation program now owns its object locally; its
script attempts another function call after trapping, which must be refused
before evaluation regardless of that call's arguments. Reset must establish a
fresh generation. Orphan-cycle and subscription retention scripts still need
concrete census responses, including orphan cycles and both pending and
post-drain measurements. Successful ordinary execution establishes none of
those retention or session guarantees.
