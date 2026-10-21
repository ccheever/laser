# i3-pilot-fix report

[observed] Runtime findings are addressed and committed. The final Pilot suite
passes **172 tests**. The workspace is **not all green**: five tests in four
targets still require migration of other lanes' synchronous child handlers and
the CLI's assertion that the pending-I/O fixture is unverified. Those files are
outside this lane's ownership. The exact integration changes are below.

[observed] Read `.lane/common.md`, `.lane/brief.md`, both supplied reviews,
AGENTS.md, repository rules/scope, and the governing design. The requested
`.lane/addendum-pass2.md` does not exist. Work stayed in this worktree; no
agents, other machines, branch changes, stash, push, or dependencies were used.

## Governing context

[observed] `llp-orient` was applied. Foundation is empty; the governing current
documents remain Draft. Scope is Pilot's implemented P26–P30 in
LLP 0007#third-iteration--llp-0001019-the-six-composition-improvements,
LLP 0001.019 §§1–5 including its panel disposition, and LLP 0001.018 §§2–3, §6.
LLP 0001.002#83-borrows-are-second-class-the-one-rule governs overlap;
LLP 0001.002#88-resources and P20 govern submitted-write uncertainty.
Withdrawn one-way read counters and native same-loop isolation were not used.
The local style skill was read for the changes spanning evaluator modules.
No design document was changed or ratified. No skill handoff is required.

## Finding dispositions

[observed] Tests named here are in
`crates/laser-pilot/src/eval/composition_tests.rs` unless another file is named.
Reproduced failures were run before their fixes. Each finding has its own
commit; the contract and integration corrections have additional commits.

| Brief item | Reproduction, fix, and regression | Commit |
|---|---|---|
| 0: async handler | The original checker rejected async handlers. Prelude now declares `async fn`; the mirror sets the async type flag explicitly because its compact signature parser cannot parse that spelling. Calls execute as child roots, stop when that root completes, and report `E_ASYNC_STALLED` when it cannot progress. `child_handler_contract_is_async_and_stalls_become_faults`, `checked_child_falsifiers_expose_retirement_through_instance_trace`, and `instances::tests::drive_stops_when_the_child_root_completes` verify this. | `e18c1b3`, `197922e`, `ffd4f6f` |
| 1: G2, submitted write | Reproduced: pending-fault returned zero abandoned IDs. Retirement now calls `cancel_wait` before collecting obligations; both pending operations retire and the submitted write contributes one RecoveryId. `child_fault_preserves_submitted_write_recovery`. | `04b8cd9` |
| 2: S1, byte backing | Reproduced with equal-length replacement: the view read the replacement. The regression now replaces with empty bytes, covering the reported panic path. A view retains the original immutable Arc in a private backing cell; materialization validates the range. `byte_view_keeps_original_storage_after_field_replacement`. | `b68c473` |
| 3: S2/S8/G9, adapters | Reproduced: close lost a parent-seeded file; a stale merge overwrote the parent's epoch. Close/restart synchronize adapters before teardown. Merges preserve local pending IDs, host epoch, and random stream; fake time never moves backwards. Launch preserves the supplied host epoch. `closing_and_restarting_idle_children_preserves_parent_adapter_updates`; `instances::tests::adapter_reply_preserves_parent_epoch_clock_and_random_stream`. | `175505c` |
| 4: S7, clock wake | Reproduced `E_ASYNC_STALLED` after child advance. Merges use `World::advance`, waking parent sleepers and applying deadlines. `child_clock_advance_wakes_parent_sleepers_and_deadlines`. | `ca504f8` |
| 5: S9, stdout | Reproduced empty stdout despite child console history. Every reply carries a drained stdout delta, appended once, including fault, init, restart, and close paths. `child_console_output_is_appended_once_including_faults_and_restart`. | `b30c45e` |
| 6: S3/S5/G3, read scopes | Reproduced missing conflicts after record update and object destructuring, plus an excess outer-scope conflict after inner return. Patterns acquire first-touch loans and propagate the source binding's scopes; path lookup no longer unions all live bindings. Temporary cleanup uses reservation IDs and preserves read/view loans. `record_update_keeps_first_touch_read_reservation`, `object_destructuring_acquires_first_touch_read_reservation`, `inner_read_binding_does_not_attach_unrelated_outer_scope`. The last test makes both inner parameters `read` because the review's literal unrestricted-parameter example is statically rejected with `E_READ_ESCAPE`. | `779fe33` |
| 7: S4, noncopyable read | Checked handle-free `read List` normalizes to default and already conflicts. The unchecked runtime path reproduced the missing reservation. `Read` and default now both acquire checked shared backing reservations. `noncopyable_read_argument_reserves_its_backing` explicitly exercises that defensive path. | `649b17d` |
| 8: G4/S6, buffers | Checked `take` already obtained its declared mode, but temporary receiver confusion and whole-cursor conflicts reproduced. Intrinsics receive explicit backing, cursor operations reserve `pos` separately, and lent views reserve `[pos,pos+n)`. Invalid positions return `E_INDEX_OUT_OF_RANGE`. `temporary_buffer_receiver_does_not_borrow_assignment_target`, `cursor_lends_disjoint_ranges_while_position_remains_readable`, `corrupted_cursor_position_traps_instead_of_underflowing`; existing cursor tests also pass. | `b4b37d0` |
| 9: G5, result access | The supplied checkout's existing checked nested-return and branch-tail cleanup tests already pass. A new annotated mutable-slice regression failed with `E_TYPE_MISMATCH`: range slicing was treated as an integer-indexed place. Ranges now evaluate as expressions, mutable slices acquire exclusive access immediately, and checked return facts also handle `Flow::Return` before block cleanup. `mutable_slice_is_exclusive_before_any_result_conversion`, existing `nested_return_cleanup_sees_exclusive_result_reservation`. | `afac07a` |
| 10: G6, ranges | Reproduced a conflict on an index outside the lent range. Views now carry their range into overlap checks; disjoint indexes/views coexist, overlapping access and backing replacement still trap. `subrange_loans_allow_disjoint_indexes_and_other_views`, `subrange_loans_still_reject_overlap_and_backing_replacement`. | `149c9be` |
| 11: G7, stored views | Direct view arguments to generic intrinsics materialize on this checkout, so the review's exact `Box.new(view)` example does not retain a view. Nested tuple payloads reproduce the missing loan traversal in Box/Frozen/Map. Liveness now walks objects, frozen/resource payloads, maps, sets, and JSON wrappers with cycle detection. `stored_views_keep_their_backing_reservations` asserts static `E_VIEW_STORED`, then tests the unchecked runtime defense. | `8a153ec` |
| 12: G8, test-only propagation | Confirmed the `cfg!(test)` branch and reproduced the old unchecked clone test losing its conflict when the branch was removed. Deleted the branch. The illegal direct-clone write still asserts static `E_READ_WRITE`; a legal checked clone/read followed by an alias write verifies the runtime conflict using real tables. Instance fixtures likewise use checked tables. Explicit malformed-runtime tests retain their documented checker codes. | `92e6435` |
| 13: G10, patch target | Not reproduced on this checkout. Generated patch signatures in `laser-sema/src/shapes.rs` already use `inout target`; generated execution retains that place. `generated_patch_updates_noncopyable_record_in_place` passes with a List-containing record and preserves the untouched list. Generic `Patch<T>.apply(own self, own current) -> T` is a distinct library operation and also passes. No prelude patch spelling change was needed. | `116b1e8` |

[observed] G1's old-checkout build finding was ignored as directed. The current
workspace builds. No review was fabricated or represented as an executed test.

## Child-fault evidence and goldens

[observed] `tests/conformance/instances/pending_fault.lsr` is now a verified
test-mode fixture. It holds a pending submitted write and read, observes two
pending operations before trapping, asserts one abandoned recovery, preserves
parent state, refuses reentry, and restarts successfully. The added
`lost_ack_fault.lsr` exercises a write whose acknowledgement was lost plus a
pending read. Both contain a user cleanup that would emit `notify` if run.

[observed] `checked_child_falsifiers_expose_retirement_through_instance_trace`
executes both fixtures through `Session::evaluate` and inspects
`Session::instance_trace(0)`: two retire records for pending-fault, one for
lost-ack, no notify records, and exactly one abandoned recovery in each,
`session/instance-0:0:0`. Additional assertions check trace uniqueness by
incarnation/sequence, unchanged parent object allocation in the lost-ack test,
empty parent pending operations, Closed fencing, and restart state.

[observed] The two new parent goldens were read before recording. Both end in
one passed test, successful restart/close, and after-drain pending count zero.
Child traces stay separate from parent goldens; the session regression is the
retirement/no-cleanup oracle. The original pending fixture's empty-abandoned
assertion was wrong under P20 and was replaced with the submitted-write count.

[observed] Two existing goldens were rerecorded only after inspecting their
actual traces (`c2c00d8`):

- `read/exclusive_callback`: mutable slicing now emits one exclusive acquisition
  directly, replacing the old shared acquisition followed by an upgrade. The
  same `E_ACCESS_CONFLICT`, source span, and retention result remain.
- `views/slice_cursor`: immutable payload retention adds two private backing
  cells (collectable 7 → 9, cursor owner 5 → 7); cursor operations no longer
  acquire unnecessary whole-cursor guards (view loan 1 → 0, exclusive loans
  4/8/11 → 2/4/6). Observed byte values, success, zero live roots, and zero
  pending operations remain unchanged.

## Verification

[observed] Final passing commands:

- `cargo build --workspace`.
- `cargo test -p laser-pilot --quiet`: **172 passed**.
- `cargo fmt --all -- --check` and `git diff --check`.
- `npm run check`: all repository checks, including 22 caps regressions.
- `laser test examples/data_module`: **7 passed**.
- `laser test examples/field_evolution`: **4 passed**.
- `laser test examples/key_encoder`: **4 passed**.
- `laser test examples/subscription`: **15 passed** on this checkout.
- The two promoted/added child fixtures pass, including their goldens, in the
  conformance run. The final corpus result is **129 passed, 0 unverified,
  3 failed**; the three remaining failures are old synchronous handler inputs.

[observed] `cargo test --workspace --no-fail-fast` reports **528 passed,
5 failed, 1 ignored**, across four failing targets. The failures are not
suppressed. The complete local output is `.lane/workspace-final.log`.
`laser test examples/worker` reports four incomplete tests and one
`E_TYPE_MISMATCH`. An isolated copy inside `.lane/`, with only its `handle`
changed to `async fn`, passes all four tests; the copy was removed afterwards.

## Integration work outside lane ownership

[observed] `.lane/common.md` forbids editing other lanes' owned files, and the
brief grants only Pilot, the approved prelude/mirror change, the pending-fault
promotion/lost-ack variant, and inspected golden updates. The remaining edits
are concrete migrations for the orchestrator:

1. Change child handlers to `async fn` in
   `examples/worker/worker.lsr` and
   `tests/conformance/instances/{fault_restart,closure_entry,object_message}.lsr`.
   Reinspect the fault-restart golden after migration. The negative fixtures
   must retain their original boundary diagnostics without the extra handler
   `E_TYPE_MISMATCH`.
2. Update the embedded handler in
   `crates/laser-cli/tests/session.rs`'s
   `instance_trace_retains_faults_and_restart_incarnations_separately_from_parent`.
3. Update synchronous handler samples in
   `crates/laser-sema/src/tests_composition.rs`'s
   `instances_require_function_items_and_data_messages`. The two prelude
   registration/agreement tests now pass with the corrected mirror.
4. Replace the obsolete pending-gap assertions in
   `crates/laser-cli/tests/iteration2.rs`'s
   `composition_child_falsifier_pins_parent_roots_and_reports_the_pending_io_gap`.
   It currently requires `status: unverified` and `E_TYPE_MISMATCH`; it should
   require a successful test-mode fixture and inspect child retirement. The
   Pilot session regression above provides the concrete oracle. Its other
   failing test, `composition_examples_execute_all_their_tests_and_preserve_the_old_client`,
   needs the worker migration from item 1.

[observed] The covering LLP 0007 already records the async amendment, while
the older snippet in LLP 0001.018 §3.8 remains synchronous; its document owner
should align that example. No document outside lane ownership was changed.

## Interfaces, decisions, and limits

[observed] Shared-contract changes are only `std/prelude.lsr`'s async handler
and its mirror in `crates/laser-sema/src/builtins_data.rs`. No changes to
laser-core, AST, semantic Tables, or Ty definitions. Pilot's `Place` gained an
optional range used by reservations, and the scheduler gained an internal
root-specific drive operation. Tests constructing Place literals were updated.

[inferred] Implementation choices where the cited design leaves detail open:

- Immutable bytes retain their existing Arc in a private Pilot cell rather
  than locking a replaceable source field. This adds an interpreter cell,
  not a byte-payload copy or a native performance claim.
- A reservation's range describes immediate indexed children of its place.
  Disjoint intervals/indexes do not conflict; whole-backing replacement still
  conflicts. Cursor `pos` is independently reserved during `take`.
- Adapter snapshots are exchanged while the parent is parked. Shared fields
  are files, environment scripts, request history, queued responses/resolutions,
  and console history. Pending IDs, random state, and host epoch stay local;
  fake clock advances are monotone and run scheduler wake/deadline logic.
- Reply stdout is a consumed delta. Snapshot console history does not itself
  append application output, preventing replay duplication.
- Malformed stored-view programs retain their loans through reachable payloads
  rather than silently releasing them. This is defense in depth, not permission
  to store views; the checker continues to reject those programs.

[observed] One explicit `LANE-STUB` documents that the builtin mirror sets
the async handler flag directly because Builder's string parser lacks async
function syntax. It produces the correct type today; general parser support is
not required for this contract. The inherited Dir.read limitation remains:
filesystem reads are synchronous, so pending retirement uses fake HTTP reads.
Native subprocess isolation, arbitrary preemption of a non-yielding handler,
and performance measurement remain outside this Pilot fix lane.

[observed] No new diagnostic code was introduced. Production Pilot code
contains these emitted/reported codes:

`E_ACCESS_CONFLICT`, `E_ASSERT_FAILED`, `E_ASYNC_STALLED`,
`E_CAPABILITY_NOT_PROVIDED`, `E_CONTRACT`, `E_DIVIDE_BY_ZERO`,
`E_DOMAIN_INVALID`, `E_FORGED_CAPABILITY`, `E_HOLE_REACHED`,
`E_INDEX_OUT_OF_RANGE`, `E_ITER_INVALIDATED`, `E_NONEXHAUSTIVE_MATCH`,
`E_OBJECT_ACROSS_INSTANCE`, `E_OVERFLOW`, `E_REFINEMENT`, `E_REGION_ESCAPE`,
`E_RESOURCE_UNCLOSED`, `E_STACK_OVERFLOW`, `E_TYPE_MISMATCH`,
`E_UNREACHABLE`, `E_UNRESOLVED_NAME`, `E_UNSUPPORTED`, `E_UNWRAP_ERR`,
`E_UNWRAP_NONE`, `E_USE_AFTER_MOVE`.

[observed] Defensive tests additionally assert checker rejection codes
`E_READ_WRITE`, `E_UNKNOWN_FIELD`, and `E_VIEW_STORED`; none is newly emitted
by Pilot. All source files remain below the 1,500-line cap.
