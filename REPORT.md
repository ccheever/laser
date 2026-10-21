# i2-wire completion report — 2026-10-21

## Scope and governing context

[observed] Read `.lane/common.md`, `.lane/brief.md`, the supplied sema/Pilot
reports, repository rules, the root LLP, the empty foundation and current
links, LLP 0001.018 §§2–3 and §6, the requested language amendment diff,
`std/prelude.lsr`, and LLP 0007. Applied `llp-orient` and `style`. The requested
`.lane/addendum-pass2.md` is absent, including at handoff.

[observed] Governing constraints are LLP 0001.002#44-refinements,
#12-tests-contracts-and-examples, #88-resources, and LLP
0007#second-iteration--folding-in-the-2026-10-21-amendments (P16–P23), with
P17's noncopyable Own modes as specified by the lane brief. No design document
or process apparatus was added; orientation handoff is none. Work stayed in
this worktree. No agents, pushes, other branches, or stashes were used.

## Delivered behavior and each stub's disposition

[observed] No `LANE-STUB` remains in `crates/laser-pilot`.

| Former stub | Disposition |
|---|---|
| `eval/program.rs`: refinement extraction | Wrapper identity and inner type come from `newtype_inners`; `refinements` selects the predicate by NodeId. AST traversal only locates that selected expression. |
| `eval/contracts.rs`: contract extraction | `Tables.contracts` selects requires, ensures, and old call nodes. The program indexes those selected AST expressions. Each old operand runs at entry and its deep snapshot is bound by the old **call** NodeId. |
| Synthetic self/result bindings | Bind the exact synthetic Param DefId using an internal environment key. Resolved paths and closure captures use that identity. A real parameter named `result` remains distinct from the ensures result; tested. |
| `eval/expr.rs` and `eval/contracts.rs`: record update | Evaluate the base and replacements once, in source order; validate the nominal definition against `record_updates`; use the existing helper to preserve omitted fields and record form. Shorthand replacements honor the checker's move facts. Objects get a fresh identity; owned collections are copied independently. |
| `eval/program.rs`: Request/Response fallback | Deleted. Checker field tables provide their shapes and identities. |
| `eval/amendment_tests.rs`: unchecked new-feature fixtures | All accepted source fixtures now pass the real checker. Invalid fixtures were rewritten with explicit discards, exhaustive obligation handling, valid conversions/bounds, and ownership passed through async function parameters or created within the child. Deliberate defensive exceptions below assert their checker diagnostics. |
| `eval/lifecycle_tests.rs::amended_scheduler` | Delegates to the checked source scheduler. |
| `eval/pass2_tests.rs`: reset retirement | Uses checked files and tables. |
| `eval/capture.rs`: capture inference | Checked execution requires ClosureInfo. The AST fallback is available only in unit-test builds with an empty definition table. A regression removes checked capture facts and verifies E_UNSUPPORTED. |
| `session.rs::checked_program`: Clone shim | Deleted, along with the ad hoc Clone dispatch fallback in the evaluator. Shared builtin metadata now resolves the runtime name. The session constructor no longer rewrites checker tables. |

[observed] Synthesized newtype calls dispatch through their FnSig's declaring
parent, including function values used as callbacks. Their parameter/receiver
modes use the checked FnSig. A parked-frame regression confirms noncopyable
constructor/extractor inputs are moved while copyable wrappers remain usable.
Async function futures retain their function DefId so contracts use the same
checked identities after suspension.

## Shared interfaces and missing facts

[observed] The only sema edit is six additive builtin dispatch names in
`crates/laser-sema/src/builtins_data.rs`:
`Eq.eq → derive.eq`, `Ord.cmp → derive.cmp`, `Clone.clone → derive.clone`,
`Debug.debug → derive.debug`, `Display.display → derive.display`, and
`Hash.hash → derive.hash`. The checked sort comparator exposed the missing
fact as `E_UNSUPPORTED: intrinsic cmp`; Clone had previously required a shim.
Names, types, modes, effects, declaration identities, and prelude signatures
are unchanged. Both prelude mirror tests pass.

[observed] No edits to `laser-core`, `ast.rs`, `tables.rs`, `types.rs`, or
`std/prelude.lsr`. Existing record-update/refinement/contract/synthetic-param
facts were sufficient; no new Tables field was needed. Pilot's
`FutureKind::Function` adds `def: DefId`; `Program` adds an index of contract
expressions and helpers for synthetic binding identities. The workspace build
checks all consumers of these Pilot interfaces.

## Verification

[observed] Commands on the completed implementation:

- `cargo fmt -p laser-pilot -p laser-sema` and scoped formatting check: pass.
- `cargo build --workspace`: pass.
- `cargo test -p laser-pilot -p laser-sema`: **111 Pilot tests and 134 sema
  tests pass**, with passing doc tests.
- `./target/debug/laser test examples/key_encoder`: **4 passed, 0 failed,
  0 errors**.
- `./target/debug/laser run .lane/smoke-first.lsr`: exit 0; stdout is
  `sum=5 total=12 pick=8` followed by newline.
- `cargo test --workspace --no-fail-fast`: all non-CLI suites pass. **19 CLI
  tests fail across 5 targets**, sorted below. The conformance aggregate has
  25 passing / 34 mismatching fixtures; subscription negatives have 3 passing /
  7 mismatching fixtures. One pre-existing CLI budget test is ignored.
- `npm run check`: pass (caps, 22 caps regressions, issues, LLP validation).
- `git diff --check`: pass. No Pilot LANE-STUB matches.

[observed] Local evidence logs are `.lane/workspace-baseline.log`,
`.lane/workspace-final.log`, `.lane/pilot-sema-wire.log`,
`.lane/wire-regressions.log`, `.lane/key-encoder.log`, and `.lane/smoke.log`.
These ignored scratch logs are not integration artifacts. Reproduce with the
commands above. The implementation checkpoint is commit `7bf5147`; the final
commit contains the focused regressions and this report.

## Workspace failure sort

### (a) Pilot/checker defects and owned fixture migrations — fixed

[observed] The baseline had 12 failing Pilot tests, predominantly newly illegal
implicit Result discards. Those were migrated. Checking the amendment fixtures
also exposed obsolete programs and the missing derived-trait dispatch metadata.
All 111 Pilot tests and 134 sema tests now pass. The record-update, contract,
refinement, capture, newtype, and prelude integration gaps listed above are
closed. No remaining workspace failure demonstrates an owned runtime defect.

### (b) HTTP/census corpus migration — leave to the corpus lane

[observed] These tests still use `Net.fetch`/`Request.url`, depend on subscription
sources that do, or expect the retired orphan-cycle census/failure behavior:

| CLI target | Failing tests |
|---|---|
| `--lib` (`src/review_tests.rs`) | `review2_fakes_replace_unused_completions`; `review2_failed_step_does_not_commit_the_old_fake_script` |
| `--test cli` | `run_and_test_render_each_trace_record_as_prose`; `oracle_suites_pass_and_subscription_pins_pending_and_drained_retention`; `subscription_regressions_keep_registrations_independent_and_recheck_delivery`; `review2_subscription_directory_keeps_all_positive_tests`; `orphan_census_fails_both_run_and_test_without_a_trap` |
| `--test conformance` | `conformance_corpus`; `subscription_negative_corpus` |
| `--test iteration2` | `resource_method_queries_join_the_declaration_with_its_checked_body`; `subscription_storage_access_and_context_use_resolved_facts` |
| `--test session` | `step_delivers_only_explicit_scripted_completions_and_stops_at_suspension`; `reset_keeps_retirement_owners_and_rejects_old_generation`; `unavailable_new_fake_apis_refuse_atomically_over_a_live_pipe`; `every_operation_over_a_live_pipe_and_two_retention_points`; `proposed_retention_session_is_adapted_and_every_response_inspected` |

[observed] Evidence: old requests report E_UNKNOWN_FIELD (`url`),
E_MISSING_FIELD (`origin`, `path`), and E_NO_METHOD (`fetch`). Subscription also
has E_RESULT_DISCARDED and cascading E_CANNOT_INFER. The orphan-census test
expects exit 1 but correctly gets exit 0 under P23. Human-rendering coverage
uses the unmigrated `async/scripted_net.lsr` fixture.

[observed] These 40 fixture stems have mismatches involving the old census,
old HTTP, explicit-discard migration, or assertion observation goldens; their
corresponding `.expected.jsonl` files need review after source migration:

- `examples/subscription/negative/`: `access_conflict`, `ended_scope`,
  `late_completion`, `noop_mutator`, `orphan_cycle`, `trap_after_mutation`,
  `wrong_listener_order`.
- `tests/conformance/async/`: `cancellation`, `clock`, `scope_order`, `scripted_net`.
- `tests/conformance/capabilities/`: `provided`.
- `tests/conformance/determinism/`: `mutator_real`, `replay`.
- `tests/conformance/forms/`: `sharing`.
- `tests/conformance/holes/`: `unreached`.
- `tests/conformance/items/`: `first_program`.
- `tests/conformance/listeners/`: `close_during_delivery`, `generation_fence`,
  `late_completion`, `registration_order`, `wrong_order`.
- `tests/conformance/match/`: `exhaustive`.
- `tests/conformance/numeric/`: `checked`, `divide_zero`, `overflow`.
- `tests/conformance/regions/`: `promote`.
- `tests/conformance/resources/`: `ended_scope`, `using`.
- `tests/conformance/retention/`: `break_cycle`, `detach`, `orphan_cycle`.
- `tests/conformance/strings/`: `unicode`.
- `tests/conformance/traps/`: `access_conflict`, `access_safe`, `assertion`,
  `iteration_invalidated`, `iteration_safe`, `partial_mutation`.
- `tests/conformance/types/`: `inout_visible`.

[observed] Golden differences are `unreachable_cycles` /
`unreachable_cycle_objects` replacing `orphan_cycles` / `orphan_objects`,
`root_sets.unresolved`, and richer assertion messages/subexpressions and
expression spans. Orphan-cycle fixtures now succeed absent a failed assertion.
No CLI tests, examples, or conformance sources/goldens were edited here.

### (c) Other failures — explicit Result discards outside this lane

[observed] Three additional CLI tests fail before execution with
E_RESULT_DISCARDED on standalone `await caps.clock.sleep(...)`:

- `src/review_tests.rs::review2_generation_is_required_for_live_handles`.
- `src/review_tests.rs::review2_pending_reassignment_keeps_value_and_type_together`.
- `tests/session.rs::due_timers_resume_in_deadline_order`.

[observed] The 41st mismatching fixture is
`tests/conformance/views/unsupported_analysis.lsr`: its intentional unsupported
analysis diagnostics now include E_RESULT_DISCARDED for the unused await.
The corpus owner should handle/discard the Result explicitly while preserving
the intended unsupported-analysis assertion. These are source migrations,
not reasons to weaken sema's new discard rule.

## Defensive exceptions, decisions, and integration limits

[observed] The following amendment fixtures intentionally bypass checking,
with exact expected error codes asserted before execution:

- Unresolved close/drop: E_RESOURCE_UNCLOSED. Tests the defensive runtime trap.
- Reusing the owner after a refused transfer: E_USE_AFTER_MOVE. The runtime
  restores the owner, but the transfer signature cannot express a returned
  owner and the checker rejects the reuse. This pre-existing ownership/API
  gap remains; fixing it is more than an additive table fact.
- Fixed-array and HashSet Schema decoding: E_UNSUPPORTED and E_MISSING_BOUND.
  These retain defensive codec coverage outside the checker-accepted subset.

[observed] Existing unchecked tests for unsupported nested await/resource
capture remain explicitly diagnostic-checked. New accepted fixtures do not
bypass the checker. The timer-close Rust fixture directly exercises the host
runtime and has no Laser source program to check.

[inferred] Implementation choices: synthetic bindings use reserved internal
DefId keys in the existing string-keyed environment; AST expression indexing
locates only table-selected contract nodes; no general environment or table
schema redesign was necessary. Borrowed callback capture inference is not a
production fallback. No new language rule or signature was chosen here.

[observed] Broader limitations from the prior Pilot report are unchanged:
no real host HTTP/TLS adapter, no generic user-Schema substitution/wire-attribute
completion, and no new session fake-installation API. The refusal of unsupported
fake installation in the CLI session test is expected; that test fails later
on its old fetch expression. This lane does not claim those features.

## Diagnostics

[observed] No new diagnostic code. Missing checked capture, contract-expression,
synthetic-param, record-update, or nominal-owner facts use E_UNSUPPORTED;
nominal runtime mismatches use E_TYPE_MISMATCH. Runtime contract/refinement
failures retain E_CONTRACT and E_REFINEMENT.

[observed] Complete Pilot source inventory: E_ACCESS_CONFLICT, E_ASSERT_FAILED,
E_ASYNC_STALLED, E_CAPABILITY_NOT_PROVIDED, E_CONTRACT, E_DIVIDE_BY_ZERO,
E_DOMAIN_INVALID, E_FORGED_CAPABILITY, E_HOLE_REACHED, E_INDEX_OUT_OF_RANGE,
E_ITER_INVALIDATED, E_NONEXHAUSTIVE_MATCH, E_OVERFLOW, E_REFINEMENT,
E_REGION_ESCAPE, E_RESOURCE_UNCLOSED, E_STACK_OVERFLOW, E_TYPE_MISMATCH,
E_UNREACHABLE, E_UNRESOLVED_NAME, E_UNSUPPORTED, E_UNWRAP_ERR, E_UNWRAP_NONE,
E_USE_AFTER_MOVE. The sema metadata-only change adds no diagnostic emission.
