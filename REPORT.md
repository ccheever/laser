# Lane 3c report

## Result and scope

[observed] Subscription passes **10/10** tests and key encoder passes **4/4**.
The starting results were 2/10 and 1/4 respectively. Subscription checks with zero
errors before and after the fix. No remaining shift-count failure was observed.
Both suites produce byte-identical runtime trace lines across two fresh runs.

[observed] Implementation commit: `e61b070` (`Align Pilot copies and callable
dispatch with checked facts`). Changes are confined to `crates/laser-pilot/`,
the authorized sema copyability API, and this report. No CLI, prelude, fixtures,
goldens, examples, dependencies, or other worktrees changed. Temporary reproduction
sources and logs are under ignored `.lane/` and are not integration artifacts.

## What changed

[observed] The checker already had a copyability implementation. It was extracted
into `laser_sema::is_copyable(&Tables, &Ty)` in `src/copyable.rs`, exported by
`lib.rs`, and the existing `Checker::copyable` now delegates to it. There is one
policy implementation, with no checker semantic change. The shared predicate
substitutes generic members and checks every enum variant, not just the active
runtime payload. A new sema unit test covers 23 copyable/non-copyable type cases.

[observed] Pilot carries checked copyability and `Tables.moves` facts through
argument preparation and parameter binding. An `own` copyable argument or receiver
keeps its source readable. True moves still leave holes. Default copyable
parameters get independent bindings; non-copyable parameters retain borrowed
places and reservations. Closure calls follow the same rules. Runtime-generated
arguments without expression facts use the existing runtime fallback, extended
for closures, ranges, and aggregates; it does not override checked types.

[observed] Sema's fallback `Clone.clone` resolution dispatches to `derive.clone`.
Strings, bytes, lists, maps, sets, tuples, enums, value records, functions,
closures, objects, and frozen handles are covered by checked source regressions.
Inherent and associated user-defined `clone` bodies keep their normal dispatch.
Object clone preserves lane 3b's behavior: a new outer object with cloned owned
fields and unchanged nested handle identities. Copying a function or frozen
handle preserves the handle.

[observed] A method-shaped call whose name is checked as a function-valued field,
with no `Tables.methods` entry, reads and invokes that field. The receiver is
evaluated once and the callable is selected before argument evaluation. Tests
cover closures, named functions, temporary receivers, and arguments that replace
the callback before invocation. Callable environments and arguments remain
rooted in World operands/frames during calls.

[observed] `trace.rs` now documents the existing root-resource close, final census,
failed-census suffix, stable ordering, and named fake-operation roots. Trace
record shape was preserved. New regression tests pin run/test epilogue order,
sequence numbers, and replay. Pilot now has 71 passing tests (63 inherited plus
8 new checked-source regressions); all lane 3b regressions remain enabled.

## Verification

[observed] Commands and outcomes:

- `cargo fmt -p laser-pilot -p laser-sema` — formatted owned changes.
- `cargo build --workspace` — passes; includes the required `cargo build` scope.
- `cargo test -p laser-pilot` — 71 passed, no ignored tests.
- `cargo test -p laser-sema copyable::tests -- --nocapture` — passes.
- `./target/debug/laser check .lane/sub-pos` — zero errors/warnings.
- `./target/debug/laser test .lane/sub-pos` — 10 passed, zero failed.
- `./target/debug/laser test examples/key_encoder` — 4 passed, zero failed.
- Two independent executions of each oracle suite — identical runtime trace
  bytes; the CLI's wall-time summary is excluded from this runtime comparison.
- `npm run check` — passes, including 22 caps regressions and LLP validation.
- `git diff --check` — passes.

[observed] `cargo test --workspace` and the complete
`cargo test --workspace --no-fail-fast` do **not** pass in this checkout.
Exactly four tests fail outside this lane's authorized changes:

1. CLI `conformance_corpus`: 24 fixtures passed, 6 unverified, 29 failed;
   stale traces plus the cancellation assertion described below.
2. CLI `subscription_negative_corpus`: 3 passed, 1 unverified, 6 failed;
   stale traces plus the late-completion assertion described below.
3. Sema `tests::prelude_cases::builtin_intrinsics_mirror_contract_without_parser`:
   the Rust builtin set lacks prelude intrinsic `trace.value`.
4. Sema `tests::prelude_cases::parsed_prelude_agrees_in_names_arity_modes_effects`:
   missing builtin lookup at `tests_prelude.rs:61` (same synchronization gap).

[observed] Everything else passes with this explicit diagnostic command; no test
was disabled in source:

```sh
cargo test --workspace -- \
  --skip conformance_corpus \
  --skip subscription_negative_corpus \
  --skip tests::prelude_cases::builtin_intrinsics_mirror_contract_without_parser \
  --skip tests::prelude_cases::parsed_prelude_agrees_in_names_arity_modes_effects
```

## Pass-2 constraints and retention evidence

[observed] Preserved lane 3b's **World-owned operand stack** choice, alongside
per-task frames and startup captures. No statement-position-await restriction
was added by Pilot; this checkout's sema independently rejects nested awaits.
Runtime-only nested-await tests still exercise operand rooting. Task completion
clears frames/operands/captures. Scheduler threads explicitly use 256 MiB stacks.
Runtime collection walks use ordered structures; there is no `HashMap` in Pilot.
Sema lookup maps are queried, not iterated by the new predicate.

[observed] Immediate cancellation, synchronous `Task.close`, scope draining,
`trace.census`, `trace.notify`, and detached Net operation roots remain covered by
existing tests. The subscription census fixture reports:

| Point | Reachable | Orphan cycles | Pending operations | Pending retained kinds |
| --- | ---: | ---: | ---: | --- |
| explicit baseline | 2 | 0 | 0 | none |
| explicit pending | 10 | 0 | 1 | buffer, token |
| explicit after-drain | 2 | 0 | 0 | none |
| runner after-drain | 0 | 0 | 0 | none |

[observed] The pending fixture still has `client` and `scope` bindings in its
live lexical block; total reachability is therefore not just the operation's two
allocations. The named fake pending root set retains exactly buffer/token.
The stricter inherited lifecycle regression
`parked_task_cancellation_releases_app_before_pending_io_retires` still passes:
only those two allocations remain before completion, then zero after retirement.

## Oracle corrections for the CLI lane

[inferred] Two existing fixture assertions conflict with cancellation being
returned at the suspended await while the child runs to completion and preserves
its body result (LLP 0001.002 §11; lane 3b K2):

- `tests/conformance/async/cancellation.lsr`: the body returns
  `Err(Cancelled)`, so `join()` returns `Ok(Err(Cancelled))`. Match
  `joined.unwrap()` to test the cancellation, rather than expecting the outer
  join Result to be `Err`.
- `examples/subscription/negative/late_completion.lsr`: the child ignores the
  fetch cancellation and returns unit; its join succeeds. The assertion
  `joined.is_err()` is wrong. Its open-registration fence still suppresses the
  callback. With `joined.is_ok()`, the original remaining assertions pass and
  the trace contains `retire` with `outcome: "completed-after-close"`.

[observed] Both corrections were verified only in ignored `.lane/` copies.
The original fixtures and goldens are untouched. The two orphan-cycle fixtures
also still expect normal `run.status: "ok"`; lane 3b intentionally made the
runner fail a valid drained run whose census finds orphan cycles. Their expected
status/header and trace need review, not a runtime relaxation.

## Every golden to re-verify

[observed] All 41 existing runtime goldens below differ. Each golden is the
fixture's same-stem `.expected.jsonl`. Reasons include inherited lane 3b changes;
this lane preserves those changes rather than restoring obsolete traces.

- **E**: root task resource close plus final retention census; subsequent sequence
  numbers shift. Run results emit `value` between close and census.
- **T**: fatal-trap runs add the final census without closing the root resource.
- **V**: reservation diagnostic now says `active view`, because local/value-field
  reservations also exist; also T.
- **P**: placeholder golden omitted the complete trace; needs the actual full
  event stream and the applicable E/T behavior.
- **C**: cancellation oracle correction above, plus the applicable epilogue.
- **O**: orphan-cycle failure status and detailed census, replacing placeholder
  success; no new diagnostic code.

| Fixture path | Reason |
| --- | --- |
| `tests/conformance/async/cancellation.lsr` | C |
| `tests/conformance/async/clock.lsr` | E |
| `tests/conformance/async/scope_order.lsr` | E |
| `tests/conformance/async/scripted_net.lsr` | E |
| `tests/conformance/capabilities/provided.lsr` | E |
| `tests/conformance/determinism/mutator_real.lsr` | E |
| `tests/conformance/determinism/replay.lsr` | E |
| `tests/conformance/forms/sharing.lsr` | E |
| `tests/conformance/holes/reached.lsr` | E |
| `tests/conformance/holes/unreached.lsr` | E |
| `tests/conformance/items/first_program.lsr` | E |
| `tests/conformance/listeners/close_during_delivery.lsr` | E |
| `tests/conformance/listeners/generation_fence.lsr` | E |
| `tests/conformance/listeners/late_completion.lsr` | E |
| `tests/conformance/listeners/registration_order.lsr` | P + E |
| `tests/conformance/listeners/wrong_order.lsr` | T |
| `tests/conformance/match/exhaustive.lsr` | E |
| `tests/conformance/numeric/checked.lsr` | E |
| `tests/conformance/numeric/divide_zero.lsr` | T |
| `tests/conformance/numeric/overflow.lsr` | T |
| `tests/conformance/regions/promote.lsr` | E |
| `tests/conformance/resources/ended_scope.lsr` | E |
| `tests/conformance/resources/using.lsr` | E |
| `tests/conformance/retention/break_cycle.lsr` | P + E |
| `tests/conformance/retention/detach.lsr` | P + E |
| `tests/conformance/retention/orphan_cycle.lsr` | O |
| `tests/conformance/strings/unicode.lsr` | E |
| `tests/conformance/traps/access_conflict.lsr` | V |
| `tests/conformance/traps/access_safe.lsr` | E |
| `tests/conformance/traps/assertion.lsr` | T |
| `tests/conformance/traps/iteration_invalidated.lsr` | V |
| `tests/conformance/traps/iteration_safe.lsr` | P + E |
| `tests/conformance/traps/partial_mutation.lsr` | T |
| `tests/conformance/types/inout_visible.lsr` | E |
| `examples/subscription/negative/access_conflict.lsr` | V |
| `examples/subscription/negative/ended_scope.lsr` | E |
| `examples/subscription/negative/late_completion.lsr` | C |
| `examples/subscription/negative/noop_mutator.lsr` | E |
| `examples/subscription/negative/orphan_cycle.lsr` | O |
| `examples/subscription/negative/trap_after_mutation.lsr` | T |
| `examples/subscription/negative/wrong_listener_order.lsr` | T |

## Decisions, remaining boundaries, and integration

[inferred] No new language-policy decision was needed. The governing context is
LLP 0007's implementation scope and P1–P3/P8 decisions, LLP 0001.002 §8.1–§8.3,
§8.6–§8.8 and §11, and LLP 0001.003 §3.2. Foundation is empty; these are current
Draft documents, with the lane brief supplying the concrete implementation task.
No design-document update or additional process machinery is needed.

[inferred] Reusing the existing copyability policy required moving its body and
leaving a checker delegation in `ownership.rs`; this avoids a second implementation
and preserves checker behavior during integration. The only added public sema
API is `is_copyable`. Tables, AST, prelude, CLI reports, and trace schemas are
unchanged. Merge the three sema file changes together; a concurrent ownership
edit should retain the delegation rather than resurrect the old private body.

[observed] No new lane stub. Existing fallbacks remain in `eval/capture.rs`
(AST capture discovery when ClosureInfo is absent) and `eval/program.rs`
(Request/Response field definitions). Existing local view binding rejection and
unsupported analyses remain. The sema lane owns the missing `trace.value`
signature, and the CLI lane owns the listed oracle/golden corrections.

## Diagnostic codes

[observed] No new diagnostic codes. Pilot emits:
`E_ACCESS_CONFLICT`, `E_ASSERT_FAILED`, `E_ASYNC_STALLED`,
`E_CAPABILITY_NOT_PROVIDED`, `E_DIVIDE_BY_ZERO`, `E_DOMAIN_INVALID`,
`E_FORGED_CAPABILITY`, `E_HOLE_REACHED`, `E_INDEX_OUT_OF_RANGE`,
`E_ITER_INVALIDATED`, `E_NONEXHAUSTIVE_MATCH`, `E_OVERFLOW`, `E_REGION_ESCAPE`,
`E_STACK_OVERFLOW`, `E_TYPE_MISMATCH`, `E_UNREACHABLE`, `E_UNRESOLVED_NAME`,
`E_UNSUPPORTED`, `E_UNWRAP_ERR`, `E_UNWRAP_NONE`, and `E_USE_AFTER_MOVE`.
The shared sema predicate emits no diagnostics. Retention failures remain
`status: "failed"` with a census message, not a new `E_` code.
