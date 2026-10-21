# Lane 4b report — 2026-10-21

[observed] The assigned CLI and oracle fixes are implemented. The conformance
runner executes every fixture: **53 verified passing, six unverified, zero
verified failures**. The subscription negative corpus has **nine verified
passing, one unverified, zero verified failures**. No shared crate, prelude,
dependency manifest, other worktree, machine, or branch was changed.

[observed] The lane cannot meet the requested all-green workspace criterion:
two existing sema prelude-consistency tests fail because `trace.value` is in
`std/prelude.lsr` but absent from the checker builtin table. The complete
workspace run, with failure collection enabled, reports only those two failed
tests. Pilot/checker gaps below also prevent verifying all language behavior.

## Commands and results

[observed] These commands were run in this worktree:

| Command | Result |
| --- | --- |
| `cargo fmt -p laser-cli -- --check` | Pass. |
| `cargo build --workspace` | Pass; zero external crates. |
| `cargo test -p laser-cli` | Pass: 7 unit, 15 CLI integration, 8 conformance integration tests. |
| `cargo test -p laser-cli --test conformance -- --nocapture` | Pass; prints every unverified mismatch for both corpora. |
| `cargo test --workspace` | Fails at the two sema prelude tests described below. |
| `cargo test --workspace --no-fail-fast` | All suites execute; only the same two sema tests fail. |
| `npm run check` | Pass: caps, 22 cap regression tests, issue format, LLP references and metadata (5.16 seconds). |
| `git diff --check` | Pass. |

[observed] `laser check`, `laser run` and `laser test` were each executed on all
59 conformance files and ten subscription negatives, individually: 207 command
invocations. Corpus counts refer to each fixture's declared mode and expected
outcome; intentional traps and rejected programs count as passing expectations.
Both example directories were also checked, run and tested.

[observed] For the positive subscription package, copy only its positive files:

```sh
mkdir -p .lane/subscription-positive
cp examples/subscription/package.json examples/subscription/client.lsr examples/subscription/tests.lsr .lane/subscription-positive/
target/debug/laser check .lane/subscription-positive
target/debug/laser run .lane/subscription-positive
target/debug/laser test .lane/subscription-positive
```

Check and run pass. Tests report nine passed and one trap on missing
`trace.census`. The unfiltered `examples/subscription` directory includes its
intentional negatives and fails compilation with 21 diagnostics, including
duplicate main definitions. Directory traversal behavior was kept explicit;
no manifest exclusion convention was introduced.

[observed] `laser check examples/key_encoder` passes. Its four tests all run:
two trap on `clone`, two on `view.len`. `laser run examples/key_encoder` reports
no main function; it is a library with test entry points. An explicit `i64`
shift-count cast fixes the example's previous legitimate conversion error.

## Review items and regressions

[observed] All review claims were reproducible by execution or direct inspection
of the reviewed code. No claim is dismissed as non-reproducible.

| Item | Change and regression |
| --- | --- |
| W1 | Removed `test_stub`; calls `laser_pilot::run_tests` with the filter. Emits each raw trace before its test record, nullable message/span, revision and a summary. Failure, trap and incomplete return exit 1. `test_runs_every_test_with_filter_trace_span_and_summary`; `failed_test_compilation_reports_errors_and_summary`. |
| W2 | Preserves Pilot trap/incomplete status even with runtime error diagnostics; diagnostics follow trace and use SourceMap spans. Returned `Err` retains error status. `run_preserves_trap_incomplete_and_err_with_runtime_diagnostics`. |
| W3 | Binary passes unlocked stdout to the CLI; host output remains buffered in Pilot, appears only after the human run record, and is preserved byte-for-byte. JSON mode retains effect records. `host_console_is_json_effect_and_follows_human_run_record`. Pilot's existing buffered implementation was inspected and left in its owning crate. |
| W4 | Formatter uses syntax `assign_ids` and `duplicate_ids`; reports duplicates and leaves that file unwritten. `formatter_uses_syntax_ids_avoids_renamed_collisions_and_refuses_duplicates`, including a retained renamed ID and a nested duplicate. |
| A1 | Every unverified fixture executes, every mismatch is counted/printed, and even an unverified golden must satisfy its header. `runner_collects_failures_and_counts_unverified`; `unverified_golden_header_disagreement_fails_without_skipping_execution`; process-runner regression and both corpus tests. |
| S1 | Keeps original PathBuf values for I/O and display; canonical paths separately identify files and order revisions. Aliases and identical repeated paths produce usage exit 2 before compilation. `duplicate_path_aliases_are_usage_errors`; `backslash_filename_roundtrips_through_format_and_check`; `package_revision_is_sorted_and_changes_with_source_text`. |
| S2 | Type queries load the file's containing directory, locate the requested file independently of source order, and select the innermost node with a checked type entry. Node traversal includes closure and self parameters. `type_query_loads_neighbors_and_chooses_checked_node` covers cross-file resolution and both parameter kinds. |
| S3 | Only top-level revision/elapsed fields are erased; nested application fields remain. `normalization_erases_only_volatile_fields_and_ignores_key_order`. |
| S4 | Position-constrained errors consume matching diagnostics before unconstrained errors. `repeated_diagnostics_are_a_multiset_and_positions_matter` tests both diagnostic orders with the broad expectation first. |
| S5 | Both partial-mutation programs create State inside main and pass it to the mutator. The mutator asserts the legal write happened before trapping. The session script still attempts forbidden reentry. `partial_mutation_fixtures_use_local_state_and_trap` and both full runtime goldens. |
| S6 | Fixture now requires `E_CLOSURE_CAPTURES_VIEW` beside current `E_UNSUPPORTED`; checker emits no `E_VIEW_ACROSS_AWAIT`. `branch_closure_fixture_requires_the_capture_diagnostic` prevents accepting unsupported alone. Fixture remains unverified because the checker misses the required capture diagnostic. |
| S7 | Each observation has its own Registration.open and callback copy. Closing one shared Listener registration leaves the other live. Laser test `same listener has independent registrations for two queries`, exercised by Rust `subscription_regressions_keep_registrations_independent_and_recheck_delivery`. |
| S8 | Immediately before each callback, delivery checks both the generation and that Registration.open. Laser tests `delivery rechecks generation before each callback` and `listener A closes B during delivery`, exercised by the same Rust regression. |

[observed] Replaying the reviewed subscription implementation from commit
`c2d299a`, with only unrelated unsupported clone calls replaced by equivalent
handle-copy operations, makes both S7 and S8 assertions fail with
`E_ASSERT_FAILED`. The fixed implementation passes both. This distinguishes
these actual lifecycle failures from the earlier clone dispatch blockage.

## Corpus counts

[observed] Verified failures are zero in every area. The last column counts
unverified execution/header/golden mismatches, which the runner reports but does
not promote to verified failures. Retention rows mismatch unfinished goldens;
ordinary successful execution supplies no retention evidence.

| Area | Verified passing | Unverified | Unverified mismatches |
| --- | ---: | ---: | ---: |
| async | 4 | 0 | 0 |
| capabilities | 3 | 0 | 0 |
| determinism | 2 | 0 | 0 |
| effects | 3 | 0 | 0 |
| forms | 4 | 0 | 0 |
| holes | 2 | 0 | 0 |
| items | 3 | 0 | 0 |
| lexical | 3 | 0 | 0 |
| listeners | 4 | 1 | 1 |
| match | 2 | 0 | 0 |
| numeric | 3 | 0 | 0 |
| regions | 4 | 0 | 0 |
| resources | 3 | 0 | 0 |
| retention | 0 | 3 | 3 |
| strings | 2 | 0 | 0 |
| traps | 5 | 1 | 1 |
| types | 2 | 0 | 0 |
| views | 4 | 1 | 1 |
| **Conformance total** | **53** | **6** | **6** |
| Subscription negatives | 9 | 1 | 1 |

[observed] Every runtime golden promoted to verified was completed only after
inspecting its events against the source's independent assertions. Its note
names those inspected records. Checks included region enter/promote/exit;
cancel/end/close order; trap and diagnostic codes; no print after logical close;
late-completion retire; and independently calculated hashes for `hello`, A, B,
`1` and `0`. Raw replay still runs twice for determinism fixtures. Normalization
does not remove application data or omit trace/enforcement/diagnostic records.

[observed] Every fixture still marked unverified, and why:

- `tests/conformance/listeners/registration_order.lsr`: `clone` traps before delivery.
- `tests/conformance/traps/iteration_safe.lsr`: `clone` traps before safe mutation.
- `tests/conformance/views/unsupported_analysis.lsr`: missing required capture diagnostic.
- `tests/conformance/retention/break_cycle.lsr`: no reclamation census.
- `tests/conformance/retention/detach.lsr`: assertions pass, but no capture-retention census.
- `tests/conformance/retention/orphan_cycle.lsr`: normal run succeeds, but no orphan-cycle census.
- `examples/subscription/negative/orphan_cycle.lsr`: same missing orphan-cycle evidence.

[observed] All paired `.session.jsonl` scripts also remain unverified. The CLI
session adapter is still an explicitly unsupported stub: Pilot exports run_main
and run_tests, but no public session API. The scripts were retained, including
partial-mutation refused reentry and reset. No successful census or session
behavior is claimed.

## Other-crate defects and integration needs

[observed] No following defect was fixed outside lane ownership:

1. **Missing checker trace.value registration.** `std/prelude.lsr:370` declares
   `trace.value`; `crates/laser-sema/src/builtins_data.rs` registers notify/census
   but not value. `cargo test --workspace --no-fail-fast` fails
   `tests::prelude_cases::builtin_intrinsics_mirror_contract_without_parser`
   (set missing trace.value) and
   `tests::prelude_cases::parsed_prelude_agrees_in_names_arity_modes_effects`
   (unwrap at `tests_prelude.rs:61`). These files are unchanged here.
2. **Missing generic clone dispatch.** `laser test
   tests/conformance/listeners/registration_order.lsr` and `laser run
   tests/conformance/traps/iteration_safe.lsr` should pass; Pilot instead traps
   `E_UNSUPPORTED: intrinsic clone`. `eval/call.rs` resolves fallback clone to
   `clone` while `builtins/mod.rs` handles `derive.clone`. String/function clone
   calls also blocked the original subscription example. The example now
   copies copyable handles directly and builds its delivery snapshot explicitly.
3. **Function-valued field invocation.** The reviewed
   `listeners/close_during_delivery.lsr` used `listener.callback()` and reached
   `E_UNSUPPORTED: intrinsic derive.callback`. It should invoke the checked field
   value. The fixture now binds that callback to a local and invokes the local,
   preserving its lifecycle assertion. Pilot `eval/call.rs` needs to honor the
   sema callable-field path rather than treating it as an inherent method.
4. **Missing view.len dispatch.** `laser test examples/key_encoder` should reach
   the codec assertions; two tests instead trap `E_UNSUPPORTED: intrinsic
   view.len` at `codec.lsr:42`. The checker and prelude provide this method.
5. **Missing census intrinsic.** Filter subscription tests by `retention census`:
   expected baseline, pending and after-drain retention records; observed
   `E_UNSUPPORTED: intrinsic trace.census` at the first call. Pilot
   `builtins/mod.rs` has no census arm. The test explicitly places the pending
   point after unsubscribe and a scheduler turn, before released completion,
   and the final point after drain. Heap-retention claims remain unverified.
6. **Task.close still suspends.** In a subscription test trace, the caller emits
   child cancel, suspends, the child runs cleanup and ends, and only then does
   the caller close its Task and Subscription resources. Pass 2 requires a
   synchronous cancellation/detach request with scope-owned later joining.
   `eval/call.rs::close_value` calls `sched.rs::close_resource`, whose task path
   joins immediately. Test source and close signatures follow the synchronous
   contract; current Pilot execution does not.
7. **Branch closure capture escapes checker tracking.** `laser check
   tests/conformance/views/unsupported_analysis.lsr` emits only E_UNSUPPORTED
   at await. The escaping branch captures xs and needs E_CLOSURE_CAPTURES_VIEW.
   The closure tracking/escape propagation in `laser-sema/src/ownership.rs`
   does not retain that capture through this if-expression binding.

[observed] Additional pass-2 integration risk: `Evaluator` still stores an Env,
active environments and temporary Values in Rust fields in `eval/mod.rs`,
rather than bindings in World task frames. [inferred] Even with published root
snapshots, this does not implement the addendum's required storage model; exact
census correctness cannot be accepted until that ownership is reconciled.

[observed] Pilot's domain guard currently emits `E_DOMAIN_INVALID`, while the
original scripted expectation names `E_DOMAIN_INVALIDATED`. Both have why
pages now, without changing either code or introducing an alias. The session
lane must settle its actual response contract. The CLI still cannot execute
those scripts without a public Pilot session implementation.

## Decisions and interface notes

[inferred] These local choices fill gaps without changing shared interfaces:

- An empty test filter result succeeds with a zero-test summary. Compilation
  failure emits diagnostics plus an error summary and runs no tests. Summary
  fields are command, passed, failed, errors, elapsed_ms and revision.
- Test trace records are emitted exactly as Pilot supplies them. Run trace
  records retain the existing CLI revision annotation. Test result spans and
  runtime diagnostics are rendered through SourceMap.
- Source display/I/O paths retain the caller's spelling, including literal
  backslashes on Unix; canonical paths supply duplicate identity, ordering,
  revision identity and checker module paths. Symbolic links remain refused.
- Golden processes run from the fixture's parent with its basename, making
  span filenames portable between worktrees without erasing them in comparison.
- Closed registration entries in a still-live watch are tombstones with empty
  callbacks. This avoids allocating or structurally editing the delivery list
  during close and lets Subscription.close keep its required io-only row.
  Removing the last open registration removes the watch and fences all old
  cleanup before replacement. The census is still needed to certify retention.
- Await expressions in cancellation/join fixtures were moved onto let RHSs to
  respect the pass-2 statement-position restriction, without changing outcomes.

[observed] Core/AST/Tables/RunReport/TestReport shapes and dependencies are
unchanged. Example-only public shapes changed: Listener holds only its callback;
Registration holds callback, open and detached flags; Watch stores registrations;
Subscription stores registration plus Task; its close and unsubscribe are
io-only. The previous task-local resource named Registration is now
RegistrationGuard. These changes are confined to owned example files.

## Diagnostic codes

[observed] No new diagnostic code was introduced. CLI-owned error emission uses
existing **E_IDENTITY_DUPLICATE, E_UNSUPPORTED, E_UNSUPPORTED_TARGET**. Usage errors
are kind error records with exit 2, without a diagnostic code. New why pages
cover the existing Pilot codes E_ASYNC_STALLED and E_DOMAIN_INVALID.

[observed] Parser/checker/runtime diagnostics are forwarded without renaming.
The current implementation source inventory of codes that can reach the CLI is:

```text
E_ACCESS_CONFLICT E_AMBIENT_AUTHORITY E_ARITY E_ASSERT_FAILED
E_ASSIGN_IMMUTABLE E_ASYNC_STALLED E_AWAIT_OUTSIDE_ASYNC E_BAD_ESCAPE
E_BAD_LITERAL E_BREAK_OUTSIDE_LOOP E_CANNOT_INFER E_CAPABILITY_NOT_PROVIDED
E_CLOSURE_CAPTURES_VIEW E_DIVIDE_BY_ZERO E_DOMAIN_INVALID
E_DUPLICATE_DEFINITION E_EFFECT_NOT_DECLARED E_FORGED_CAPABILITY
E_HOLE_REACHED E_IDENTITY_DUPLICATE E_IMPLICIT_CONVERSION
E_INDEX_OUT_OF_RANGE E_INVALID_TRY E_ITER_INVALIDATED E_LONE_SURROGATE
E_MISSING_BOUND E_MISSING_FIELD E_MOVE_OUT_OF_PLACE E_NONEXHAUSTIVE_MATCH
E_NOT_CALLABLE E_NO_METHOD E_OBJECT_IN_FROZEN E_OVERFLOW E_PRIVATE_ITEM
E_PROFILE_NOT_FIRST E_REGION_ESCAPE E_RESOURCE_IN_REGION
E_RESOURCE_UNCLOSED E_SHADOW_SAME_BLOCK E_STACK_OVERFLOW E_TYPE_MISMATCH
E_UNEXPECTED_CHARACTER E_UNEXPECTED_EOF E_UNEXPECTED_TOKEN E_UNKNOWN_FIELD
E_UNREACHABLE E_UNRESOLVED_NAME E_UNSUPPORTED E_UNSUPPORTED_TARGET
E_UNTERMINATED_STRING E_UNWRAP_ERR E_UNWRAP_NONE E_USE_AFTER_MOVE E_VIEW_STORED
```
