# Lane 2c report — 2026-10-21

[observed] Completed `.lane/brief.md` and checked the sema requirements in
`.lane/addendum-pass2.md`, preserving P1–P13. Read the prior lane report at
`.lane/lane2b-report.md`; the root report had been removed by integration.
Implementation commits preceding this report are `3862b55`, `5bab5b5`, and
`e4c015d`. The final commit contains this report and the last callable-bound fix.

## Evidence

[observed] These commands pass:

- `cargo build --workspace`.
- `cargo test -p laser-sema`: 88 tests, none ignored; 24 parser-based review and
  integration regressions in `crates/laser-sema/src/tests_review.rs`.
- `cargo test --workspace`: all unit, integration, conformance, and doc tests.
- `./target/debug/laser check examples/subscription/client.lsr examples/subscription/tests.lsr --human`:
  zero errors and zero warnings.
- `./target/debug/laser check examples/key_encoder/codec.lsr examples/key_encoder/tests.lsr --human`:
  zero errors and zero warnings.
- `cargo fmt -p laser-sema -- --check` and `git diff --check`.
- `npm run check`: caps, 22 caps regressions, issue formatting, LLP references,
  and metadata pass. New source files were staged before the check.

[observed] Initial testing reproduced I0's two failing prelude agreement tests.
After the integration fixes, a parser-based baseline reproduced all remaining
listed defects except K8 and the already-correct trait-bound portion of A2.
The initial review run passed I0, P14, and K8, with 17 failing test functions;
A2 failed only its positive IEEE comparison case. The tests now pass without
changing either example package or conformance fixtures.

## Findings and regression tests

[observed] Every test below runs Laser source through the real parser and then
sema. Names are in `tests::review_cases`.

| Item | Result | Regression test |
|---|---|---|
| I0 | Fixed: register `trace_value`, including its test boundary and `io` row. Both prelude agreement tests pass. | `i0_trace_value_contract_and_test_boundary` |
| P14 | Fixed: each shift operand is integer-checked independently; the result retains the left type and `trap` effect. | `p14_heterogeneous_integer_shift_counts` |
| A1 / G7 | Fixed: object declarations and instantiated stores reject resource owners, including generic payloads. Direct resource field declarations get a precise `Handle<Scope>` rewrite. Value owners and `Handle<R>` remain legal. | `a1_g7_objects_cannot_own_resources` |
| A2 | Trait-bound claim not reproducible: float sorting and generic `Ord`/`Hash` calls already produced `E_MISSING_BOUND`. Fixed the accompanying operator bug: IEEE float comparisons do not require `Ord`. | `a2_floats_are_not_ord_or_hash_but_have_ieee_operators` |
| G1 | Fixed: indirect calls use the same call checker, retaining modes, effects, uses, test restrictions, instantiation, and bounds through aliases and branch alternatives. Restricted function-to-value conversions are checked. | `g1_indirect_calls_keep_the_callable_contract`; `g1_contracts_survive_aliases_branches_and_inferred_effects` |
| G2 | Fixed: constants are dependency-ordered before function bodies. Both annotated and inferred cycles are diagnosed with `E_CANNOT_INFER`. | `g2_constants_are_typed_before_bodies_and_cycles_rejected` |
| G3 | Fixed: frozen payloads and read-only views cannot be mutated through a mutable binding. Frozen handle rebinding remains legal. | `g3_frozen_payloads_and_readonly_views_are_immutable` |
| G4 | Fixed: shorthand field patterns use ordinary binding logic, retaining borrowed mode and resource accountability. | `g4_shorthand_patterns_preserve_borrowed_fields` |
| G5 | Fixed: captures are validated against the restored enclosing move and partial-move state. | `g5_closure_captures_check_enclosing_move_state` |
| G6 | Fixed: async method futures capture the receiver using its self mode; borrowed value receivers cannot escape. | `g6_async_methods_capture_the_receiver` |
| G8 | Fixed: accountable temporaries remain tracked until consumed, closed, or diagnosed at discard; wildcard payloads and expression-bodied closures are covered. | `g8_discarded_resource_temporaries_stay_accountable`; `g8_resource_temporaries_are_transferred_or_borrowed_until_statement_end` |
| G9 | Fixed: short-circuit flow joins the skipped and evaluated paths. Conditional close cannot satisfy an unconditional obligation. | `g9_short_circuit_merges_skipped_resource_paths` |
| K2 | Fixed: local bindings and assignments inspect capture regions against destination lifetime, and region block results inspect captured regions. A locally used closure inside its region remains legal. | `k2_assignments_cannot_hide_region_captures`; `k2_region_closure_cannot_escape_through_a_block_result` |
| K3 | Fixed: resolving a plain assignment target does not clear moves or read its old value. RHS checking and consumption precede restoring the destination. | `k3_assignment_checks_rhs_before_restoring_ownership` |
| K4 | Fixed: `let` and `for` patterns use the exhaustiveness engine and name missing constructors. | `k4_let_and_for_patterns_must_be_irrefutable` |
| K6 | Fixed: potentially failing casts are rejected with a checked-conversion rewrite; proven safe casts add no effects. All ten integer types expose numeric `try_from`. | `k6_only_infallible_casts_are_permitted`; `k6_masked_byte_cast_proves_safety` |
| K7 | Fixed: map indexing requires `K: Ord`. The existing place behavior was already correct and is pinned by copyable/non-copyable result tests. | `k7_map_indexing_requires_ord_and_is_a_place` |
| K8 | Not reproducible: lane 2b already accepts `-9223372036854775808` as `i64`, while rejecting its positive magnitude and a smaller negative literal. No literal implementation change needed. | `k8_signed_minimum_literals_are_valid` |
| K9 | Fixed: an unconditional loop without a break is `Never`, including return, argument, and annotated initializer positions. | `k9_infinite_loop_has_never_type_in_every_context` |
| K10 | Fixed: unknown primitive associated functions report `E_NO_METHOD`; ordinary unknown instance methods retain that code. | `k10_unknown_primitive_associated_functions_are_diagnosed` |

[observed] The earlier integration test expecting `E_MISSING_BOUND` for
`f64 < f64` was corrected, with a comment citing §6. Its independent failures
for missing structural `Debug` and float `Hash` remain asserted.

## Oracle reconciliation

[observed] P14 first made both example packages check clean. The strict K6
implementation then exposed one diagnostic at `examples/key_encoder/codec.lsr:23`:
its `i64` to `u8` cast. Inspection showed the oracle is correct: `n & 255` is
within `0..255`, and XOR with 128 preserves that range. LLP 0001.002 §6 permits
casts that cannot fail and bounded range proofs. The checker now records a
small range proof for literals, immutable bindings, bitwise masks, and branch
unions. It accepts this oracle without accepting an unconstrained narrowing
cast. Mutable locals retain their full type range, preventing stale proofs
across assignments, loops, or inout calls. No oracle diagnostic remains.

## Decisions and limits

[inferred] Implementation choices beyond the literal brief:

- Keep `Ty::Fn`, `FnSig`, and the AST shapes unchanged. Add callable contracts
  to the existing semantic tables. An inferred function-valued local can retain
  `own` or `inout`; the existing source spelling `fn(T)` describes default-mode
  parameters. Converting a function with different modes to that plain type is
  `E_TYPE_MISMATCH`. A plain stored/returned function type cannot erase `uses`;
  wrap the call in a closure capturing the provided capability instead. This
  avoids inventing function-type syntax or silently losing obligations.
- Function-value creation checks the callee's final inferred `uses` against the
  lexical provisions at creation, even when the value is never called. Indirect
  calls also contribute call edges and obligations. Branch alternatives retain
  their combined effects, bounds, and restrictions; incompatible modes are
  rejected. Assignment histories are joined conservatively.
- Preserve lane 2b's test-only trace rule: probes may run in tests and private
  helper/listener paths reachable only from tests. `Caps.fake` still requires
  a test body. I0 applies the trace rule to `trace.value` too.
- Use existing `E_CANNOT_INFER` for constant dependency cycles, rather than
  adding a second diagnostic code. This does not expand the accepted constant
  expression language.
- Range proofs are deliberately bounded to expression facts and immutable
  bindings. They are sufficient for the key encoder, not general numeric
  constraint solving. Integer type-range inclusion also accepts safe signed/
  unsigned widening. `as` between distinct float types, or float and integer,
  remains rejected; numeric `int.try_from` supplies a checked integer result.
- `int.try_from<T>` accepts integer or float primitives and returns `Option` of
  the receiver's integer type with an empty row. Float conversion truncates
  toward zero; non-finite inputs or out-of-range results return `None`. Other
  source types are `E_TYPE_MISMATCH`. No `float.to_i64`/`from_i64` intrinsic was
  needed by these oracles.
- Resource temporaries are tracked through expression evaluation and transfers;
  statement completion and closure completion diagnose those left behind.
  Pattern wildcards diagnose discarded accountable payloads. This also keeps
  a resource temporary accountable while a default-mode argument borrows it.
- Scoped local closures can retain region captures while their destination
  remains inside that region. Assignment to an outer destination, an escaping
  use, or a region result carrying such a capture is rejected.

[observed] No lane stubs, dependencies, external services, processes on other
machines, subagents, pushes, or edits to other worktrees were used. Changes
outside `crates/laser-sema/` are the explicitly requested numeric prelude
signatures and this report. Existing v0 limits on general closure escape,
views across suspension, and unsupported language constructs remain. No
runtime execution, cancellation, retention, or performance claim is made here.

[observed] The pass-2 sema behavior already present remains covered: transient
region results and `promote` are legal, async resource cleanup requires an async
context, `Task.close` is synchronous, and `clock.sleep`/`yield_now` return
`Future<Result<(), Cancelled>>`. Statement-position await remains the selected
v0 policy, with `E_UNSUPPORTED` naming `await-in-expression` elsewhere.

## Integration notes

[observed] `Tables` gains `callables: HashMap<NodeId, Vec<Callable>>`.
`Callable` contains an instantiated `FnSig`, generic substitutions, and an
optional test-only intrinsic name. Types/substitutions are resolved before
handoff; effects and uses are refreshed after inference. Multiple entries
represent possible branch/assignment alternatives. An indirect call remains
indirect in `Tables.resolutions`: Pilot must evaluate its actual function
handle, not choose a branch's declaration from the checker table.

[observed] Pilot needs the newly registered `trace.value` and `int.try_from`
intrinsics. The numeric target is available from the resolved primitive method;
all ten integer receiver types share the `int.try_from` intrinsic name. Primitive
method and other definition IDs have shifted; identify builtins by their names
and checked receiver types, never hard-coded IDs. The prelude comparison test
now selects the correct receiver when several types share an intrinsic name.

[observed] The only new diagnostic code is **`E_RESOURCE_IN_OBJECT`**. Its message
is **“an object field may hold a resource only as Handle<R>”**. A direct resource
field gets a mechanical type rewrite such as `Handle<Scope>`; changing ownership
at the constructor remains the author's job. The orchestrator/CLI lane must add
its `laser why` page. CLI documentation is outside this lane's ownership.

[observed] The complete set of emitted sema diagnostic codes is:

```
E_AMBIENT_AUTHORITY
E_ARITY
E_ASSIGN_IMMUTABLE
E_AWAIT_OUTSIDE_ASYNC
E_BREAK_OUTSIDE_LOOP
E_CANNOT_INFER
E_CAPABILITY_NOT_PROVIDED
E_CLOSURE_CAPTURES_VIEW
E_DUPLICATE_DEFINITION
E_EFFECT_NOT_DECLARED
E_FORGED_CAPABILITY
E_IMPLICIT_CONVERSION
E_INVALID_TRY
E_MISSING_BOUND
E_MISSING_FIELD
E_MOVE_OUT_OF_PLACE
E_NONEXHAUSTIVE_MATCH
E_NOT_CALLABLE
E_NO_METHOD
E_OBJECT_IN_FROZEN
E_PRIVATE_ITEM
E_REGION_ESCAPE
E_RESOURCE_IN_OBJECT
E_RESOURCE_IN_REGION
E_RESOURCE_UNCLOSED
E_SHADOW_SAME_BLOCK
E_TYPE_MISMATCH
E_UNKNOWN_FIELD
E_UNRESOLVED_NAME
E_UNSUPPORTED
E_USE_AFTER_MOVE
E_VIEW_STORED
```

## Governing context

[observed] `llp-orient` scoped this work to the checker and authorized prelude
changes. Foundation is empty. The relevant current documents are
[LLP 0007](llp/0007-v0-implementation.plan.md#checker-policy-decisions-taken-during-integration--2026-10-21)
(P1–P13 and the assigned v0 subset),
[LLP 0001.002](llp/0001.002-fire-language.spec.md#85-legal-combinations)
(containment, §4.5 call contracts, §5 patterns/control flow, §6 numeric behavior,
§8 ownership, and §9 capabilities), and
[LLP 0001.003](llp/0001.003-fire-toolchain.spec.md#21-the-diagnostic-record)
(diagnostics and semantic facts consumed by Pilot). No LLP status or policy
ratification was changed. The remaining integration handoff is the CLI why page
and runtime intrinsic support described above; no additional process document
is required.
