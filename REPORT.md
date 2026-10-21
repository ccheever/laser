# Lane 3b report

[observed] Work is confined to `crates/laser-pilot/` and this report. No shared
AST/sema/prelude interfaces, dependencies, CLI files, or other worktrees changed.
The starting Pilot suite had 34 passing tests; the completed suite has 63.

## Verification

- `cargo fmt -p laser-pilot` — formatted the owned crate.
- `cargo build --workspace` — passes (also satisfies the required `cargo build`).
- `cargo test -p laser-pilot` — 63 passed, none ignored.
- `cargo test --workspace` — one checker-owned failure:
  `tests::prelude_cases::builtin_intrinsics_mirror_contract_without_parser`.
  Its expected prelude includes `trace.notify`, `trace.census`, and `trace.value`,
  but the checker builtin table in this worktree does not. No sema edits made.
- `cargo test --workspace -- --skip tests::prelude_cases::builtin_intrinsics_mirror_contract_without_parser`
  — passes. Sema already marks
  `tests::prelude_cases::parsed_prelude_agrees_in_names_arity_modes_effects`
  ignored with the stale reason that the parser is a stub. No additional test
  was disabled in source.
- `target/debug/laser run .lane/smoke-first.lsr` — exits 0, `run.status = "ok"`,
  final census has zero reachable objects, orphan cycles, and pending operations.
  `smoke_program_buffers_expected_output` runs the same source through the real
  parser/checker and asserts `RunReport.stdout == "sum=5 total=12 pick=8\n"`.
  This checkout's CLI does not render that buffer in its default JSON output;
  human console rendering remains I3, owned by the CLI lane.
- `npm run check` — passes, including all 22 caps regressions and LLP references.
- `git diff --check` — passes.

## Review items and evidence

[observed] Regressions live in `src/eval/review_tests.rs`,
`src/eval/lifecycle_tests.rs`, `src/eval/intrinsic_tests.rs`, and
`src/sched_tests.rs`. Source fixtures use the real parser; checker facts are used
where the current checker accepts the fixture. Runtime-only fixtures explicitly
exercise the defensive evaluator path with empty tables when the checker cannot
accept the construct. The older hand-built AST regressions remain enabled.

| Item | Result and regression |
| --- | --- |
| R1 | Bindings/call environments, captured future startup state, value operands, and pending lvalue operands live in `world.schedule.tasks[t]`. Finished tasks clear them. `census_sees_running_and_parked_frames_then_releases_them`, `nested_await_keeps_operands_in_world`, `temporary_assignment_target_is_rooted_across_await`. |
| R2 | Immediate cancellation was already implemented and reproduced by the baseline cancellation test. Added detached operations with buffers/tokens, synchronous task close, and scope-owned draining. `cancellation_detaches_without_waiting_for_host_completion`, `cancelled_fetch_pending_roots_are_only_buffer_and_fenced_token`, `parked_task_cancellation_releases_app_before_pending_io_retires`. The last test measures exactly two reachable allocations while cancelled I/O is pending, then zero after completion. |
| R3 | Census now reads running/parked frames, operands, captures, constants, deliveries, reservations and unconsumed results directly. The fake Net root set is `root_sets.fake_net_pending`; `trace.census` includes all requested fields. Heap census already walked unreachable edges and eliminated zero-count objects to a fixpoint; retained that algorithm. `resource.handle` was already dispatched, verified by `custom_resource_close_runs_once_and_handles_return_closed` and `refusing_close_leaves_resource_open_and_owner_readable`. |
| R4 | Runner emits the post-drain census and fails runs/tests with a message naming orphan objects. No new diagnostic code. `runner_fails_test_and_run_on_orphan_cycles`. |
| A1 / G5 | Reproduced double evaluation before fixing. Iterable place is evaluated once and read through the saved place. `indexed_iterable_is_evaluated_once`. |
| G1 | Reproduced missing exclusivity before fixing. Reservations carry loan identities, so writes through the lent place work while alias reads/writes conflict. `exclusive_inout_allows_lent_writes_but_rejects_alias_callbacks`. |
| G2 | Interrupted joins no longer close a still-running target. `interrupted_join_leaves_target_open_for_scope_drain`. |
| G3 | Chose the permitted explicit rejection: `E_UNSUPPORTED: local-view-binding`, for explicit or checker-inferred local view types. `local_view_binding_is_explicitly_unsupported`. |
| G6 | Constructors use the resolved parent and variant IDs, preserving nominal identity across same-named modules. `same_named_enums_in_distinct_modules_keep_resolved_identity`; existing `imported_variant_aliases_follow_checked_resolution` also passes. |
| G7 | Reproduced stale pending queue before fixing. Every public completion retires its queue entry. `public_complete_removes_pending_operation`. |
| K1 | Reproduced copyable source remaining readable and projected moves writing unit. `Value::Moved` holes and empty cells now trap on reads, including aggregate reads; writes can reinitialize them. `move_leaves_a_hole_in_cells_fields_and_elements`. |
| K2 | Cancelling an already-Done task was already a no-op. The reproducible bug was cancellation before an eventual successful body return overwriting that result at join. Fixed both parked and late join delivery. `completed_body_result_survives_cancellation`. |
| K3 | Reproduced self-join stall before fixing. Scope close skips its executing child. `child_closing_its_scope_never_joins_itself`. |
| K4 | Constants are cached once per World/program execution. The checker currently rejects object constants; the runtime-only identity regression is `constant_object_identity_is_cached`. |
| K5 | Reproduced handle-only clone before fixing. A derived object clone allocates an outer object and copies its fields; nested handles keep identity. `derived_object_clone_allocates_and_preserves_nested_handles`. |
| K6 | Reproduced missing waiter wakeups before fixing. All outcomes wake waiters; traps still prohibit execution in the invalid domain. Holes propagate while allowing orderly cleanup and remaining scope drains. `hole_and_trap_wake_waiters_with_the_original_outcome`, `hole_runs_orderly_cleanup_and_wakes_joiner`. Ordinary `Err` values travel as completed body values. |
| K8 | Reproduced absent local/value-field iteration guards before fixing. Reservations cover those places too. `iteration_reserves_local_and_value_field_collections`. |
| K9 | Preserve return/break/continue and already-propagating errors, including an implicit Result error, while emitting a separate cleanup `error` record. Fatal cleanup traps still invalidate the domain. `cleanup_refusal_preserves_return_break_and_existing_error`, `cleanup_trap_keeps_return_operand_and_invalidates_domain`. |
| K10 | A refusing close returns its error, leaves the resource open, and does not consume an explicit caller's owner binding. `refusing_close_leaves_resource_open_and_owner_readable`. |
| I1 | Added all six view intrinsics and integer `try_from` dispatch for every integer destination. `every_prelude_intrinsic_has_a_dispatch_path` checks all 123 distinct names in this prelude plus incoming view/conversion names and `resource.handle`. `view_intrinsics_preserve_elements_and_check_bounds`, `integer_try_from_uses_each_destination_type`. `float.to_i64` / `float.from_i64` are absent from this prelude, so their conditional requirement did not apply. |
| I2 | Kept console output buffered. `host_console_remains_buffered`, `smoke_program_buffers_expected_output`. |
| I3 | No CLI edits. See smoke evidence above. |

## R1 choice and integration details

[inferred] Chose the **explicit per-task operand stack**, rather than depending
on a checker restriction to statement-position awaits. Evaluated values awaiting
consumption, callback collection outputs, loop iterables, cleanup return/break
operands, and intermediate assignment/index places are stored in World. The
nested-await regression currently passes through the real checker as well.
The scheduler still uses its existing explicit 256 MiB task-thread stack size.
All runtime walks use ordered collections; even the enum-parent fallback scans
the ordered definition vector rather than iterating a sema HashMap.

[observed] Public Pilot implementation shapes changed (other crates still build):

- `Evaluator` no longer exposes a Rust-owned `env`; use its entry methods.
- `TaskRecord` gains `frames`, `operands`, `place_operands`, and `start`;
  `delivery` carries `RuntimeResult<Value>` so a join can deliver a trap/hole.
- `Place` gains inherited loan IDs and reference enumeration;
  `ReservationKind` gains `Exclusive`.
- `Value` gains `Moved`; `Payload` gains operation buffer and completion token
  variants. These are internal runtime representations, not language types.
- `Operation.request` becomes explicit buffer/token references plus a detached
  flag. Request history stores detached value snapshots; `net.requests()`
  constructs frozen records when queried. Scope/resource IDs in scheduler
  metadata are weak identity/fence metadata, not ownership roots.
- `World` gains constant caching, the first fatal failure, direct checked reads,
  and `trace_census`. `Trace::emit` accepts borrowed field names.
- Run/Test report shapes are unchanged. A retained orphan cycle produces
  `status: "failed"`; run failure text is in the retention trace, and tests
  additionally carry the message in `TestReport.message`.
- The runner now closes its root task result handle after observing the result;
  expect one additional root-resource close record and a final retention record.

## Decisions and remaining boundaries

[inferred] Constants initialize lazily on first use and cache for the World
lifetime; a fresh test/run/reset starts a fresh cache. The specification did not
settle eager versus lazy initialization.

[inferred] When implicit cleanup refuses, preserve the open resource under a
named `refused_cleanup:<id>` World root, emit its refusal, and return the refusal
if no earlier flow/error is in progress. A later successful close removes that
root. This avoids silently losing accountability; a general library-level
`try_close` ownership-transfer protocol remains outside this lane.

[inferred] Ordinary errors and holes drain valid task scopes; fatal traps retain
the domain's refusal policy and run no further application cleanup. Retention
failure status applies after a valid drain, and does not replace a fatal trap or
stalled execution. Non-drained census records use label `stopped`.

[observed] Existing lane stubs remain: AST capture inference when ClosureInfo is
absent (`eval/capture.rs`) and Request/Response field fallback definitions
(`eval/program.rs`). No new external dependency or cross-lane stub was added.
The current checker does not yet accept trace probes, resource-owner captures,
or all custom close/refusal paths; the lifecycle test helper prints the exact
checker diagnostics when using its runtime-only fallback. Object constants are
also explicitly unsupported by current sema. These cases need checker-lane
integration, not further Pilot dispatch work.

## Diagnostic codes

[observed] No new runtime diagnostic codes. Pilot can emit:
`E_ACCESS_CONFLICT`, `E_ASSERT_FAILED`, `E_ASYNC_STALLED`,
`E_CAPABILITY_NOT_PROVIDED`, `E_DIVIDE_BY_ZERO`, `E_DOMAIN_INVALID`,
`E_FORGED_CAPABILITY`, `E_HOLE_REACHED`, `E_INDEX_OUT_OF_RANGE`,
`E_ITER_INVALIDATED`, `E_NONEXHAUSTIVE_MATCH`, `E_OVERFLOW`, `E_REGION_ESCAPE`,
`E_STACK_OVERFLOW`, `E_TYPE_MISMATCH`, `E_UNREACHABLE`, `E_UNRESOLVED_NAME`,
`E_UNSUPPORTED`, `E_UNWRAP_ERR`, `E_UNWRAP_NONE`, and `E_USE_AFTER_MOVE`.
There is deliberately no `E_RETENTION_LEAK`. Trace probes outside test mode and
local view bindings name their unsupported construct with `E_UNSUPPORTED`.
