# Conformance fixtures

[observed] `cargo test -p laser-cli --test conformance -- --nocapture` executes
all 59 `.lsr` fixtures under this directory: 53 verified passing, six unverified,
zero verified failures. Unverified fixtures execute and their full mismatches
are printed together at the end. They never count as verified passes.
`laser --list-fixtures` returns the area/name/mode/expect inventory and counts.

Every fixture begins with `//! mode:`, repeatable `//! expect:`, and `//! note:`.
Only error expectations may repeat. `error CODE@line:col` checks one-based
Unicode scalar coordinates. Errors are a multiset: missing, extra and repeated
diagnostics are checked. Position-constrained expectations match first.
Warnings cannot satisfy an error expectation; usage exit 2 cannot satisfy one.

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

[observed] These fixtures remain unverified:

| Fixture | Missing evidence or observed mismatch |
| --- | --- |
| `listeners/registration_order` | Pilot traps on `clone` before delivering listeners. |
| `traps/iteration_safe` | Pilot traps on `clone` before independent-list mutation. |
| `views/unsupported_analysis` | Checker emits `E_UNSUPPORTED` but misses required `E_CLOSURE_CAPTURES_VIEW`. |
| `retention/break_cycle` | No heap census establishing cycle reclamation. |
| `retention/detach` | Source assertions pass, but no census of released captures. |
| `retention/orphan_cycle` | Run succeeds, but no census establishing an orphan cycle. |

Their unfinished goldens are retained instead of accepting incomplete evidence.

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
The CLI session adapter still reports unsupported because Pilot exports no
session API. The partial-mutation program now owns its object locally; its
script attempts another function call after trapping, which must be refused
before evaluation regardless of that call's arguments. Reset must establish a
fresh generation. Orphan-cycle and subscription retention scripts still need
concrete census responses, including orphan cycles and both pending and
post-drain measurements. Successful ordinary execution establishes none of
those retention or session guarantees.
