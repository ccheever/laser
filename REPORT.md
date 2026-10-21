# i3-sema-fix delivery

[observed] Read `.lane/common.md`, `.lane/brief.md`, both blind reviews, the
previous sema report, AGENTS/rules/scope fence, the root and current LLP context,
LLP 0001.019 including its panel disposition, LLP 0007 P26–P31, the v0 decisions,
and the prelude. `.lane/addendum-pass2.md` does not exist in this checkout.
Used `llp-orient` and `style`; orientation handoff: none. The governing additions
are LLP 0001.019 §§1–5 and LLP 0007's third iteration; no proposal was ratified.

[observed] All thirteen checker findings have fixes and regressions. There are
183 passing sema tests (18 new tests). Each primary finding has its own commit;
three later commits strengthen related regressions and close bypasses found
while reviewing the fixes. Every implementation commit followed formatting,
`cargo build --workspace`, and a passing `cargo test -p laser-sema`.

**The whole-workspace done condition is not met.** Four corpus fixtures and six
Pilot tests use object-crossing view origins that G2 must reject. G7 also exposes
a runtime list-range defect. These belong to other lanes; details and repairs
are below. No fixture expectations were changed or re-recorded.

## Finding-by-finding evidence

[observed] Tests are in
`crates/laser-sema/src/tests_composition_review.rs`. Each regression was executed
and observed failing before its fix, then passed with the complete sema suite.
The before/after logs are ignored worktree artifacts in `.lane/`.

| Finding | Reproduction and fix | Commit(s) | Regression test(s) |
|---|---|---|---|
| S1 | Generic message variables were accepted before later constraints resolved them to function types. Spawn checks now queue message types until body inference finishes; unresolved messages fail and do not enter `recoverable`. A later-resolved `i53` message succeeds. | `85f89ac` | `instance_messages_are_checked_after_body_inference` |
| S2 | A generic projection omitted `T`, including nested generic payloads, without an obligation diagnostic. Omitted fields now use the existing conservative dropping predicate, `contains_obligation`. | `ce7b3e1` | `generic_projections_cannot_discard_potential_obligations` |
| S3 | Fresh assignments and branch unions certified the old input origin. Internal `StorageOrigin::Unknown` now represents fresh/unknown storage, assignments replace provenance, and branch merges retain every alternative. Same-input-only branches still pass. | `c025e4c` | `fresh_storage_is_preserved_in_origin_branch_unions` |
| S4/G5 + G4 | The second impl both required generated `of` and replaced the first impl's effect row. Requirements are snapshotted before constructor generation; shared callable contracts come from the trait, while authority bounds join receiver footprints. Both impl orders are tested. A related accepted A-to-B conversion through a `Self`-returning adapter was also reproduced; receiver-dependent argument/result contracts now reject as outside the fixed-record subset. | `c8722ef`, `567c024` | `trait_adapter_contracts_survive_multiple_implementations`, `trait_adapter_fields_keep_the_declared_effect_row`, `shared_trait_records_cannot_change_self_types_between_receivers` |
| S5 | `provide c as console` removed the source read fact. Provided aliases now call `bind_access`; calls and function values snapshot read capabilities, and finalized declared/inferred `uses` contracts reject their unrestricted implicit transfer. Nested provision and ordinary writable provision are covered. | `7c972cf` | `provision_keeps_read_facts_on_direct_and_implicit_capabilities` |
| S6 | Implicit `?` conversion to a frozen projection omitted allocation effects and its call edge. Explicit generated calls and `?` now share effect/edge recording, including read capability checks. The regression checks both inferred `alloc` and the conversion's related call-site diagnostic. | `68f7f60` | `try_conversion_records_effects_and_call_edges` |
| S7/G1 | Reassigning a read object into a writable local allowed writing/capturing it; rebinding a live record-update base also passed. Every path assignment now calls `bind_access`, and update-borrow checking runs independently of alias rebinding permission. | `9219aaa` | `path_assignment_transfers_read_facts_to_writes_and_captures`, `record_update_keeps_base_borrow_during_local_rebinding` |
| S8 | Explicit `<string>` was ignored and `<i53>` failed without expected context. Generated enum conversions now receive the original generic-argument path, instantiate explicit arguments/fresh variables, constrain the target, and select a unique matching payload. Speculative matching restores inference bindings but retains spent fuel. | `343d755` | `enum_from_honors_explicit_and_inferred_type_arguments` |
| S9 | Stubbing the getter body added `E_READ_WRITE` to a separate caller; private interface lookup lacked a summary. A declaration prepass finalizes receiver modes before bodies are removed, materializes those modes in the stubbed declarations, and preserves inferred-mode provenance. Function and private item summaries are now published. | `8b2656f` | `stubbing_preserves_inferred_receiver_declarations`, `interface_queries_include_private_inferred_declarations` |
| G2 | Both object-field view and immutable-bytes mutable-range examples checked. Origins now mark crossings based on the base owner as well as the selected value. Mutable range results require a mutable buffer type. A destructuring bypass was subsequently reproduced and fixed, including nested record patterns. | `5005b97`, `111ca9f` | `views_cannot_claim_storage_reached_through_a_shared_owner`, `mutable_ranges_require_mutable_buffer_storage` |
| G3 | Read was erased with `W_READ_REDUNDANT`, and opaque message storage lacked the boundary rejection. `Cursor` and `Slice` are now explicitly handle-bearing. A nested `List<List<Cursor>>` bypass was subsequently reproduced: recursion guards now stop repeated field expansion without skipping type arguments. **Nuance:** the review's exact `read c: Cursor; c.take(1)` example already produced `E_ASSIGN_IMMUTABLE` before the fix, so its claim of complete acceptance was not reproduced; erasure and missing boundary diagnostics were. | `9e73c3d`, `d8a0901` | `opaque_storage_types_keep_read_and_instance_restrictions` |
| G6 | Matching `self` into `c` inferred read and then rejected the method's legal write. Record, enum, loop, guard, assignment and branch aliases are now tracked; loop aliases reach a fixed point across iterations. Unknown calls and unsafe constructs retain the declared mode conservatively. A read-only matched getter still infers read. | `5bfc107` | `read_inference_tracks_pattern_and_assignment_aliases` |
| G8 | The patch expansion contained cloning, while its structured body contained only field names. The body now retains per-field clone/conversion operations, and borrowed patch Set payloads require cloning whenever noncopyable. | `69eac3d` | `patch_lowering_retains_clone_and_conversion_operations` |

## G7: dynamic reservation evidence

[observed] No static loan-conflict rule was added. The checker still reports
`shared-access-reservation` as `dynamic`, as LLP 0001.018 §3.5 requires. Both
review programs pass `laser check`.

The exact function bodies were run with small owned buffers from `main`:

```laser
fn f(inout c: Cursor) {
  let v = c.peek(1)
  let _ = c.take(1)
  let _ = v.len()
}
fn g(inout xs: List<u8>) {
  let v = xs[0..1]
  xs.push(2)
  let _ = v.len()
}
```

[observed] Commands and outcomes:

| Command | Outcome |
|---|---|
| `./target/debug/laser check .lane/g7-cursor.lsr` | Exit 0 |
| `./target/debug/laser run .lane/g7-cursor.lsr --json --records .lane/g7-cursor.records.jsonl` | Exit 101; reservation acquired at seq 5; seq 6 traps `E_ACCESS_CONFLICT`, `write conflicts with an active view`, at `c.take(1)` |
| `./target/debug/laser check .lane/g7-list.lsr` | Exit 0 |
| `./target/debug/laser run .lane/g7-list.lsr --json --records .lane/g7-list.records.jsonl` | Exit 101; seq 5 traps **`E_TYPE_MISMATCH: expected integer`**, before any range-view reservation or `push` |

[observed] Thus cursor enforcement is confirmed; **the list program is a runtime
defect**, not evidence of the required reservation conflict. The runtime lane
should inspect range initializers' place classification: `eval/places.rs`
classifies every index as a place and converts its key with `as_index()`, while
range evaluation belongs in `eval/access.rs::slice_expression`. This is an
[inferred] cause, not a runtime fix claimed here. A `LANE-STUB` beside sema's
range handling records the handoff. The complete sources/traces remain in
ignored `.lane/g7-{cursor,list}.*` files.

## Validation and cross-lane integration

[observed] Validation on the final code:

| Check | Result |
|---|---|
| `cargo fmt -p laser-sema` / `git diff --check` | Pass |
| `cargo build --workspace` | Pass |
| `cargo test -p laser-sema` | 183 passed; doc tests pass |
| `npm run check` | Pass: budgets, 22 caps tests, issue format, LLP references/metadata |
| `laser test examples/subscription` | 15 passed |
| `laser test examples/key_encoder` | 4 passed |
| `laser test examples/data_module` | 7 passed |
| `laser test examples/field_evolution` | 4 passed |
| `laser test examples/worker` | 4 passed |
| Positive package checks | Pass for all five; subscription check names `client.lsr` and `tests.lsr` explicitly because raw `check examples/subscription` also walks the deliberate negative fixtures |
| `cargo test --workspace --no-fail-fast` | **Fails in two targets**, detailed below; independent targets all run |

[observed] The conformance runner reports **126 passed, 1 unverified, 4 failed**.
The four failures all contain the old acceptance of an `@p` view reached through
an object handle:

- `tests/conformance/read/exclusive_callback.lsr`
- `tests/conformance/views/result_alias_write.lsr`
- `tests/conformance/views/result_header.lsr`
- `tests/conformance/views/result_return_delivery.lsr`

[observed] Read the expected traces and the new diagnostic traces. The old
expectations execute the invalid header and test dynamic reservations; the new
traces diagnose `E_VIEW_ORIGIN` and prevent entry to the invalid closure. This
change is required by G2's base-owner rule, not a runtime reservation regression.
The corpus lane should either make these static origin negatives and record that
reason, or rewrite them using a legal value-owned backing to preserve the
dynamic test's purpose. No expectation was blindly updated. A `LANE-STUB` next
to owner classification names this integration obligation.

[observed] The unverified `instances/pending_fault.lsr` also still mismatches its
success header. This checkout's `instance.spawn` builtin signature remains
synchronous while P30's amended handler and this fixture are async. The runtime
lane explicitly owns that `builtins_data.rs` row; it is byte-for-byte unchanged
by this lane.

[observed] Pilot reports **145 passed, 6 failed**. Each failure occurs in its
source-check helper with `E_VIEW_ORIGIN`, before Pilot execution:

- `borrowed_callback_holding_mutable_view_conflicts_at_read_acquisition`
- `borrowed_result_is_reserved_before_return_cleanup_delivery`
- `checked_callable_modes_and_view_aliases_use_checker_facts`
- `inout_result_is_exclusive_before_cleanup_and_writable_in_caller`
- `nested_return_cleanup_sees_exclusive_result_reservation`
- `result_view_blocks_second_handle_until_last_use`

[observed] These are in
`crates/laser-pilot/src/eval/composition_tests.rs`, owned by the runtime lane.
They need the same legal-origin rewrite as the corpus; do not weaken G2 to
restore their previous acceptance. Full logs are `.lane/workspace-tests.log`
and `.lane/npm-check.log`.

## Shared interfaces and remaining work

[observed] The only shared Rust shape change is in `laser-sema/src/tables.rs`:

```rust
GeneratedBody::Patch {
    target: Ty,
    fields: Vec<String>,
    operations: Vec<ProjectionField>,
}
```

[observed] `operations` retains `name`, `source`, `clone`, and `conversion` for
each selected field. Existing `fields` remain so this worktree and the runtime
lane can build independently. **The runtime must read `operations`**: find the
patch member by `name`, update the target member named `source`, clone the Set
payload when required, and follow any conversion descriptor. Current Pilot
matches `Patch { fields, .. }` and copies payloads unconditionally, so the normal
patch examples pass, but it does not consume the new metadata. The precise
`LANE-STUB` is beside this enum field. This report does not claim that consumer
integration is done.

[observed] `Tables.summaries` now includes private function/type/item
declarations, including their finalized inferred receiver access. Its public
Rust type is unchanged. `check_package_with_stubs` also retains its public
signature. `StorageOrigin`, deferred boundary checks, and capability-transfer
snapshots are checker-internal. No changes to `laser-core`, syntax `ast.rs`,
`types.rs`, `std/prelude.lsr`, or `builtins_data.rs`; no external dependencies.

[observed] Tracked changes are confined to `crates/laser-sema/` and this report.
No agents, other worktrees/branches/machines, pushes, stash, new tracker,
apparatus, or design documents were used. Ignored validation artifacts stay in
this worktree's `.lane/`. All Rust files remain below 1,500 lines.

## Decisions in implementation gaps

[inferred] These choices implement the requested fixes; they are not new
ratified language design:

- Reject unresolved instance message shapes after body inference, and publish
  `recoverable` only once the function-item and message checks both pass.
- Reject potentially accountable omitted generic fields at declaration time,
  reusing the existing dropping rule instead of adding per-instantiation code.
- Represent fresh/unknown storage explicitly; view origins and pattern aliases
  conservatively retain every possible owner and any handle crossing.
- Retain one shared trait record, its declared effect/type contracts, and the
  union of receiver authority. Reject `Self` in argument/result positions: those
  fields are not one fixed callable type across receivers. Separate records per
  receiver remain unimplemented.
- Preserve read aliases in `provide`, but reject their implicit passage through
  unrestricted `uses`; an explicit `read` parameter is the supported contract.
- Match generic conversions speculatively without leaking candidate bindings;
  all attempts still spend inference fuel, and ambiguity is diagnosed.
- Materialize inferred receiver access in stubbed declarations through the same
  declaration prepass as normal checking. No normal caller diagnostics or
  implementation-body facts are copied to fabricate probe agreement. This fixes
  the reported receiver facet; summary hashes remain presentation, not cache keys.
- Keep read inference conservative over uncertain calls, shared pattern names,
  retention, and unsupported constructs. Loop alias sets reach a fixed point;
  valid methods can retain Default rather than receive a read proposal.
- Preserve the old patch field-name vector while adding lowering operations for
  the separately owned runtime consumer.

## Diagnostic vocabulary

[observed] **No new diagnostic code** was introduced. Regressions exercise
`E_OBJECT_ACROSS_INSTANCE`, `E_RESOURCE_UNCLOSED`, `E_VIEW_ORIGIN`,
`E_EFFECT_NOT_DECLARED`, `E_READ_WRITE`, `E_READ_ESCAPE`, `E_INOUT_OVERLAP`,
`E_TYPE_MISMATCH`, `E_ASSIGN_IMMUTABLE`, `E_ARITY`, `E_AMBIGUOUS_FROM`, and
`E_UNSUPPORTED`, plus preservation/removal checks for `W_READ_REDUNDANT`.
`E_ACCESS_CONFLICT` is still emitted by Pilot, not by sema.

[observed] Complete checker emission vocabulary after this lane:

```text
E_AMBIENT_AUTHORITY, E_AMBIGUOUS_FROM, E_ARITY, E_ASSIGN_IMMUTABLE,
E_AWAIT_OUTSIDE_ASYNC, E_BREAK_OUTSIDE_LOOP, E_CANNOT_INFER,
E_CAPABILITY_NOT_PROVIDED, E_CAPTURE_AUTHORITY, E_CLOSURE_CAPTURES_VIEW,
E_DUPLICATE_DEFINITION, E_EFFECT_NOT_DECLARED, E_FORGED_CAPABILITY,
E_IMPLICIT_CONVERSION, E_INFERENCE_BUDGET, E_INOUT_OVERLAP, E_INVALID_TRY,
E_MISSING_BOUND, E_MISSING_FIELD, E_MOVE_OUT_OF_PLACE, E_NONEXHAUSTIVE_MATCH,
E_NOT_CALLABLE, E_NO_METHOD, E_OBJECT_ACROSS_INSTANCE, E_OBJECT_IN_FROZEN,
E_PRIVATE_ITEM, E_READ_ESCAPE, E_READ_WRITE, E_REGION_ESCAPE,
E_RESOURCE_IN_OBJECT, E_RESOURCE_IN_REGION, E_RESOURCE_UNCLOSED,
E_RESULT_DISCARDED, E_SHADOW_SAME_BLOCK, E_TYPE_MISMATCH, E_UNKNOWN_FIELD,
E_UNRESOLVED_NAME, E_UNSUPPORTED, E_USE_AFTER_MOVE, E_VIEW_ACROSS_AWAIT,
E_VIEW_ORIGIN, E_VIEW_STORED, N_READ_SELF, W_CONTRACT_ASSERTED_NOT_PROVED,
W_READ_REDUNDANT
```
