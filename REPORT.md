# Lane 2e — second checker review fixes

Date: 2026-10-21

[observed] All fifteen distinct findings reproduce through the real parser on
the starting revision (`f3a1823`). G6 duplicates S7. The initial
`cargo test -p laser-sema review2 -- --nocapture` run failed all fifteen
regression groups after correcting the resource declarations to the parser's
signature-only syntax. No finding was dismissed as not reproducible.

[observed] Implementation is confined to `crates/laser-sema/`, plus this report.
There are no new dependencies, stubs, public table fields, or AST/interface
changes. The first implementation commit is `bb6cc70`; the final commit includes
the additional integration fixes, expanded regressions, and this report.

## What works

[observed] Source regressions are in `crates/laser-sema/src/tests_review2.rs`:
21 test functions cover the requested findings and related positive cases.

| Finding | Implemented behavior |
| --- | --- |
| S1 | Callable identity contracts attach only to direct function variables. Reading or assigning an aggregate field cannot substitute a sibling's contract. Field stores still check contract erasure. |
| S2 | Equality unification is symmetric. Directional assignment reverses function parameter variance, preserves result covariance, and keeps container arguments invariant. |
| S3 | Projection suppression applies only along the immediate place chain. Nested call/constructor arguments receive ordinary move checks. |
| S4 | Flow snapshots carry closure sources and joins union the alternatives. Each read records its sources; closure creation snapshots nested captured closures, so later assignments cannot rewrite earlier captures. |
| S5 | Overwrite checks inspect the destination resource path. Replacement obligations are registered beneath that path, preserving sibling owners. |
| S6 | Callable erasures schedule instantiated generic-bound checks at the end of the enclosing body, after inference. |
| S7 / G6 | Plain destinations are resolved without reading their old values. RHS checking precedes move-state restoration; moved parents remain invalid, and field/index operands are still checked. |
| S8 | `f32 as f64` is accepted without adding an effect; narrowing remains rejected. |
| S9 | Field-call resolution substitutes receiver type arguments before deciding whether a field is callable. |
| S10 | Negative integer patterns are checked against the signed minimum's magnitude; the minimum itself stays legal. |
| G1 | Break values and their captured regions are checked against the target loop's lifetime, including labelled exits. Enclosing regions and Region parameters remain available at that destination. |
| G2 | Loop expressions retain all break-value closure/callable sources and exit flows. Local view closures remain legal until they escape. |
| G3 | Function joins recursively union result effects and intersect parameter effects. Calls through named-function alternatives use the joined signature while retaining modes, bounds, and call edges. |
| G4 | An owning record-rest pattern that omits an accountable field is rejected. Borrowed record-rest patterns remain legal. |
| G5 | Discarded `if`/`else` and `match` arms must first have a common type. The old integration expectation was corrected. Discarding an accountable branch result still fails. |

[observed] Validation commands and results:

- `cargo fmt -p laser-sema`: completed; formatting limited to the owned crate.
- `cargo build --workspace`: passes.
- `cargo test -p laser-sema`: 113 passed, none ignored.
- `cargo test --workspace --quiet`: 280 passed; the existing manual performance
  test is ignored. Includes the conformance and subscription-negative suites.
- `./target/debug/laser check .lane/sub-pos --human`: zero errors and warnings.
- `./target/debug/laser check examples/key_encoder --human`: zero errors and warnings.
- `npm run check`: budgets, 22 caps regressions, issues, LLP metadata, and references pass.
- `git diff --check`: passes.

[observed] The addendum's existing sema behavior remains covered by the prelude
agreement and integration tests: Task.close is synchronous; sleep/yield return
Result-bearing futures; containment is checked at declarations/stores; promote
removes regions; async cleanup requires an async context; trace probes enforce
their test reachability boundary. Sema retains the existing
`E_UNSUPPORTED` restriction for `await-in-expression` rather than expanding
Pilot's supported evaluation positions.

## Decisions and integration notes

[inferred] G5 and the required positive subscription fixture need one narrow
interpretation of P5: a standalone `await` (or its direct `?`) at the end of a
block in an unused branch is a suspension statement, with its result discarded.
The subscription's `Err(_) => { await yield_now() }` arm therefore joins its
unit-producing sibling. Consumed branches retain the awaited result type.
Other unused arm values, including `{ 1 }` versus `{ false }`, must still join.
This policy is explicitly tested and should be carried into LLP 0007 by the
integrator; this lane did not edit documents outside its ownership.

[inferred] S1 uses the brief's permitted direct-variable restriction instead of
introducing aggregate alias tracking. Ordinary field types carry the callable
contract after storage; own/inout or uses contracts that cannot be represented
by plain function types continue to be rejected at erasure.

[inferred] S2 conservatively keeps all nominal container arguments invariant;
this does not introduce special covariance for immutable containers. G4 uses
the expressly permitted rejection strategy rather than synthesizing hidden
owners for omitted fields. Dynamic indexed resource overwrites are conservative:
an outstanding obligation on the containing collection prevents silent loss.

[observed] Declaration queries summarize all assigned closure effects; checking
uses the sources captured at each read. This can make a mutable local's query
summary broader than a particular use. Callable contracts retain the existing
conservative union across assignments.

[observed] P1–P13 remain covered by the integration suite. P14 is the
heterogeneous-integer shift-count rule in `tests_review.rs`; the supplied
lane2b brief and LLP 0007 table end at P13. No policy was inferred from the
missing table row or changed here.

## Missing or stubbed

[observed] No requested finding remains open and no stub was introduced. No
unrelated workspace failure was observed. Existing unsupported analyses and
dynamic enforcement boundaries remain as reported by `laser check`.

## Diagnostic codes

[observed] No new diagnostic code was introduced. These fixes use
`E_TYPE_MISMATCH`, `E_USE_AFTER_MOVE`, `E_CLOSURE_CAPTURES_VIEW`,
`E_RESOURCE_UNCLOSED`, `E_MISSING_BOUND`, `E_REGION_ESCAPE`, and
`E_EFFECT_NOT_DECLARED`.

[observed] The complete sema code inventory remains:

```text
E_AMBIENT_AUTHORITY E_ARITY E_ASSIGN_IMMUTABLE E_AWAIT_OUTSIDE_ASYNC
E_BREAK_OUTSIDE_LOOP E_CANNOT_INFER E_CAPABILITY_NOT_PROVIDED
E_CLOSURE_CAPTURES_VIEW E_DUPLICATE_DEFINITION E_EFFECT_NOT_DECLARED
E_FORGED_CAPABILITY E_IMPLICIT_CONVERSION E_INVALID_TRY E_MISSING_BOUND
E_MISSING_FIELD E_MOVE_OUT_OF_PLACE E_NONEXHAUSTIVE_MATCH E_NOT_CALLABLE
E_NO_METHOD E_OBJECT_IN_FROZEN E_PRIVATE_ITEM E_REGION_ESCAPE
E_RESOURCE_IN_OBJECT E_RESOURCE_IN_REGION E_RESOURCE_UNCLOSED
E_SHADOW_SAME_BLOCK E_TYPE_MISMATCH E_UNKNOWN_FIELD E_UNRESOLVED_NAME
E_UNSUPPORTED E_USE_AFTER_MOVE E_VIEW_STORED
```
