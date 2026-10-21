# i2-sema-fix report

[observed] Completed the fourteen findings in `.lane/brief.md` against starting
commit `f4a2f5a`. Read `.lane/common.md`, the brief, both reviews, repository
rules, and the governing LLPs. `.lane/addendum-pass2.md` was absent at startup
and remained absent on recheck; no pass-two instructions could be read.
All work was performed in this worktree, without agents, other machines,
stashing, or pushing.

## Verification

[observed] These checks pass:

- `cargo fmt --check`
- `cargo build --workspace`
- `cargo test -p laser-sema`: 146 tests.
- `cargo test -p laser-pilot`: 127 tests.
- `cargo test --workspace`: 421 tests passed; the existing manual performance
  measurement is ignored. This includes 98 verified conformance fixtures and
  12 verified subscription negative fixtures.
- `npm run check`: budgets, 22 caps tests, issue formatting, and LLP references
  and metadata pass.
- `./target/debug/laser test examples/key_encoder`: 4 tests passed.
- `./target/debug/laser test examples/data_module`: 6 tests passed.
- Subscription positive package: 15 tests passed. Copied `client.lsr`,
  `tests.lsr`, and `package.json` into `.lane/subscription-positive/`, then ran
  `./target/debug/laser test .lane/subscription-positive`. This is the same
  isolation used by the existing CLI oracle integration test, which also passes.

[observed] The brief's literal command
`./target/debug/laser test examples/subscription examples/key_encoder examples/data_module`
exits 2: the CLI accepts one test path and an optional filter, not three paths.
Testing `examples/subscription` directly recursively includes its intentional
negative fixtures (duplicate mains, rejected programs, and seeded failing tests).
Testing `tests.lsr` alone does not load its companion implementation. The positive
package and negative fixtures were therefore verified separately. CLI behavior
was not changed. Logs and the isolated positive package are untracked under
`.lane/`.

## Findings and commits

[observed] Every fixed finding has a regression test observed failing before
its fix and passing afterward. Checker tests below live in
`crates/laser-sema/src/tests_amendment_review.rs`; they can be run together with
`cargo test -p laser-sema amendment_review`. Findings 2 and 11 share a commit,
as the brief specifically requested.

| Brief finding | Reproduction and fix | Fix commit | Regression test |
|---|---|---|---|
| 1. Predicate nonlocal exits | Reproduced acceptance of a returning `requires`. Predicates now use isolated Boolean return/flow/loop contexts; reject their own `return` and `?`, while a nested closure may return locally. | `74fef8c` | `predicates_reject_nonlocal_exits` |
| 2. Closure parameter alias | Reproduced the typed `wrap` / `let g = f` example with no errors. Initialize callback provenance at every parameter binding and resolved parameter read; aliases retain it. | `80059d7` | `closure_parameter_aliases_keep_borrowed_origins` |
| 3. Consuming helpers | Reproduced `Patch<Unresolved>.apply` accepting two owners and returning one. Added argument/payload discard checks, including `ok_or`, collision constructors, discarded map/set keys, fold accumulators, and a rejecting refinement `try_new`. Nested identical container types no longer hide obligations. | `127905a` | `consuming_helpers_preserve_all_obligations` |
| 4. `List.zip` | Reproduced copying an `Unresolved` element into the result. Require `Clone` for both receiver and argument element types, including generic elements. | `f0b7072` | `zip_requires_clone_for_both_inputs` |
| 5. Constructor recursion | Reproduced self-recursion through `try_new`. Synthesized `new` and `try_new` have edges to the refinement predicate; direct, mutual, and helper-mediated cycles fail totality. | `0255624` | `refinement_constructors_participate_in_totality_cycles` |
| 6. `old` entry scope | Reproduced `old(y)` with postcondition-local `y`. Resolve snapshot operands in saved entry scopes; nested synthetic `result` is unavailable and local shadowing cannot change the entry binding. | `8285808` | `old_operands_resolve_only_entry_bindings` |
| 7. Exit ownership | Reproduced a postcondition reading the returned/moved list. Record postcondition place reads and validate them against normal, explicit-return, and `?` exit states, including partial moves; exempt `old` reads. | `73a3ded` | `postcondition_reads_observe_every_exit_move_state` |
| 8. `Schema.schema_name` | Reproduced Pilot's `E_UNSUPPORTED: intrinsic schema_name`. Register `derive.schema_name` and implement dispatch using the checked, substituted Schema type. | `c167186` | Pilot `derived_schema_name_executes_for_records_and_generic_calls` in `eval/schema_tests.rs` |
| 9. Refinement `for` loops | Reproduced direct `for` in a predicate; also cover a looping helper. Include `For` in transitive non-totality detection. | `b9ec1e9` | `refinement_totality_rejects_direct_and_transitive_for_loops` |
| 10. Generic obligations | Reproduced `clear_any<T>` accepting a possible `Unresolved` payload. `Param` and unresolved `Infer` conservatively carry obligations in dropping operations; resolve known inference bindings first. | `a980c72` | `generic_dropping_operations_conservatively_preserve_obligations` |
| 11. Generic callback retention | The exact default-mode `id<T>(x: T) { x }` example is already rejected here with `E_MOVE_OUT_OF_PLACE`. The underlying retention hole reproduces with legal `store<T: Clone>` calling `xs.push(x.clone())`, which previously accepted a borrowed callback. Reject borrowed closures at generic parameter boundaries; only declared non-own function parameters promise no retention. Preserve returned closure origins through owning/generic calls. | `80059d7` | `generic_calls_cannot_retain_borrowed_callbacks` |
| 12. Update base borrow | Reproduced moving the update base inside a replacement expression. Keep its place borrowed through every replacement; reject moves, mutation, and moving closure captures. Pilot also reserves the base against mutation through object aliases. | `3028732` | `record_update_borrows_base_through_field_evaluation`; Pilot `record_update_reserves_object_base_against_alias_mutation` in `eval/checked_tests.rs` |
| 13. Inferred `Schema` | Reproduced `List.empty()` passing `to_value` before a later `push(caps.clock)`. Unknown types no longer prove traits. Defer unresolved trait requirements and recheck them after body inference, before publishing checked facts; also covers `Ord`. | `1ca3592` | `inferred_trait_bounds_are_rechecked_after_later_constraints` |
| 14. JSON work bound | Confirmed the missing field and reproduced a parse succeeding despite a supplied exhausted work budget. Add `Limits.max_work`, default it in `json.limits`, and share fuel across parsing and typed decoding, including region ingress. Exhaustion returns `JsonError.Limit { what: "max_work" }`. | `bdb511d` | Pilot `work_limit_rejects_before_allocation_and_counts_parse_nodes` in `builtins/json_tests.rs`; `typed_ingress_shares_parse_and_decode_work_budget` in `eval/schema_tests.rs` |

[observed] The final intrinsic audit also reproduced an accepted `type R = List<List<Unresolved>> where false` with `R.try_new(rows)`. Added its failing/passing case to finding 3 and folded the fix into that finding’s commit before handoff. Non-refinement `try_new` remains ownership-preserving.

[observed] `Set` and `HashSet` remain Schema types. Typed work-budget tests also
exercise successful Set decoding. No implementation was removed for Grok's
rejected set-mapping claim.

## Corpus reconciliation

[observed] The final commit includes the report and these fixture reconciliations
under the brief's explicit corpus-update instruction. No CLI implementation or
other lane's compiler crate was changed.

- `tests/conformance/json/{limits,schema}.lsr`: add `max_work: 8388608` to the
  three explicit `Limits` literals. Existing byte/depth assertions and success
  expectations remain intact; their existing golden traces still match.
- `tests/conformance/forms/record_update.lsr`: the original success fixture
  calls `next(counter)` inside `{ ..counter, n: next(counter) }`.
  Inspection showed `E_ACCESS_CONFLICT` at that call because it mutates the
  borrowed base. Changed its expectation to that trap and re-recorded only
  after inspecting the trace: task open/spawn/resume, access trap, task end,
  after-drain census with no pending operations or cycles, failed test summary.
  The note records why the former success expectation was invalid. Existing
  Pilot tests still verify ordinary record updates and fresh object identity.
- The two `orphan_cycle.expected.jsonl` files: inspection found exactly one
  changed record in each. Only the object's numeric type ID advances by one
  (`842 -> 843` in conformance, `840 -> 841` in subscription negatives), because
  adding the builtin field consumes a DefId. The cycle membership, count,
  retention quantities, lifecycle, and successful run are unchanged. Asserted
  that this was the sole semantic JSON difference before updating the files.

## Interfaces and integration

[observed] No changes to `laser-core`, `ast.rs`, `tables.rs`, or `types.rs`.
Checker state and helper changes are private. `Schema.schema_name` now names
its implementation intrinsic `derive.schema_name`; its Laser signature is
unchanged.

[observed] The explicitly approved public signature change is:

```laser
pub frozen type Limits = { max_bytes: size, max_depth: size, max_work: size }
```

The prelude, builtin field table, default runtime value, parser, typed decoder,
and affected corpus call sites agree. Downstream explicit `Limits` literals
need the new field. Using `{ ..json.limits(), max_work: n }` preserves other
defaults. Builtin definition numbering changes; integrations with numeric DefId
trace goldens may need the same inspected adjustment.

[observed] Matching Pilot changes are limited to the executable Schema method,
record-update reservations, and JSON work accounting. No new dependencies,
process checks, configuration, external tracker, or runtime stubs were added.
The obsolete record-update `LANE-STUB` comment was removed now that syntax
support exists.

## Decisions where the spec left room

[inferred] Reuse existing diagnostic codes; predicate-local `return` is
`E_TYPE_MISMATCH`, propagation is `E_INVALID_TRY`, static update conflicts are
`E_INOUT_OVERLAP`, and aliases retain Pilot's `E_ACCESS_CONFLICT` enforcement.

[inferred] Validate every exit against every recorded postcondition read,
conservatively, without proving predicate branch conditions. `old(...)` is the
explicit entry observation. Defer unknown trait checks to the end of the item,
when all body-local unifications are available; no whole-program rechecking is
needed. Generic dropping operations remain conservative even for bounded type
parameters, as directed by the brief.

[inferred] Schema names use the declared unqualified type name and recursively
printed generic arguments (for example `Data`, `List<i53>`), or the source
primitive spelling. They are descriptive names, not new wire identity rules.

[inferred] Default JSON work allowance is 8,388,608 logical units; existing
1,048,576-byte and depth-64 defaults remain. Charge input bytes before buffer
allocation, one unit per parsed value and parsed string, one per decoded node,
record field search/check costs, enum variant search, and a conservative
quadratic allowance before collection insertion/collision checks. Typed decoding
shares the parser's remaining budget, including `decode_in`. This is a
logical work budget, not a wall-clock or instruction counter. APIs without a
`Limits` argument (`from_value`, `to_value`, `encode`, `print`) keep their
existing interface; `from_value` does not gain a caller-selectable budget.

## Diagnostics

[observed] No new diagnostic codes. The fixes use or propagate
`E_TYPE_MISMATCH`, `E_INVALID_TRY`, `E_VIEW_STORED`, `E_CLOSURE_CAPTURES_VIEW`,
`E_RESOURCE_UNCLOSED`, `E_MISSING_BOUND`, `E_UNRESOLVED_NAME`,
`E_USE_AFTER_MOVE`, `E_INOUT_OVERLAP`, and Pilot's `E_ACCESS_CONFLICT`.
Contracts retain `W_CONTRACT_ASSERTED_NOT_PROVED`. The new JSON limit is a
`JsonError.Limit` value, not an `E_` diagnostic.

[observed] Complete diagnostic inventory referenced by non-test checker sources:
`E_AMBIENT_AUTHORITY`, `E_ARITY`, `E_ASSIGN_IMMUTABLE`, `E_AWAIT_OUTSIDE_ASYNC`,
`E_BREAK_OUTSIDE_LOOP`, `E_CANNOT_INFER`, `E_CAPABILITY_NOT_PROVIDED`,
`E_CLOSURE_CAPTURES_VIEW`, `E_DUPLICATE_DEFINITION`, `E_EFFECT_NOT_DECLARED`,
`E_FORGED_CAPABILITY`, `E_IMPLICIT_CONVERSION`, `E_INFERENCE_BUDGET`,
`E_INOUT_OVERLAP`, `E_INVALID_TRY`, `E_MISSING_BOUND`, `E_MISSING_FIELD`,
`E_MOVE_OUT_OF_PLACE`, `E_NONEXHAUSTIVE_MATCH`, `E_NOT_CALLABLE`, `E_NO_METHOD`,
`E_OBJECT_IN_FROZEN`, `E_PRIVATE_ITEM`, `E_REGION_ESCAPE`,
`E_RESOURCE_IN_OBJECT`, `E_RESOURCE_IN_REGION`, `E_RESOURCE_UNCLOSED`,
`E_RESULT_DISCARDED`, `E_SHADOW_SAME_BLOCK`, `E_TYPE_MISMATCH`,
`E_UNKNOWN_FIELD`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_USE_AFTER_MOVE`,
`E_VIEW_STORED`, `W_CONTRACT_ASSERTED_NOT_PROVED`.

[observed] No requested finding remains stubbed. Integration caveats are the
missing addendum, the explicit `Limits` interface change, numeric trace IDs,
and the example-command limitations described above.
