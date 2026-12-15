## Friction

* In a retry probe, passing `edit verdicts: results.as_mut_slice().take(0)`
  produces LSR0105 (expected MutSlice[u32], found Slice[u32]) then LSR1003
  on further accesses. Used a separate one-word grant and a full grant.
  The desired
  mutable prefix exists as `dst.as_mut_slice().take_mut(0)`. That form
  passed the empty ticket destination probe.
* `var out: FixedArray[u32,64]=fixed_new()` fails LSR0002 expected binding
  name at the reserved word. Used `results`. A diagnostic suggesting a
  non-keyword would avoid the extra lookup.

## Unmodified integration

With exact_native, exact_typography, exact_app_calls, exact_canvas_images
and app-modules,ibex-carrier the stock and adapted contract targets fail.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
```

The stock and adapted oracle targets fail in the same three cases.
semantics/difftest/src/mirror.rs:176:35 attempts to insert at 278848,
3670016 and 1094713344 in an empty vector. See the run logs and the
integration section of evidence.json. The failing cases are
`a_direct_action_matches_lean_after_commit_and_after_refusal`,
`programs_match_ledger` and `seeded_observation`. Neither reference
fixture is changed. Both Cargo targets return status 101 in both arms.
The adapter and baseline commands are under integration.runs in the
evidence. The full logs in the scratch ce-data directory retain the
compiler and panic output.

## Session integration

The frozen group join has no provider for the core-plan data session
work target, visit_due_bounded, run_due_at or deliver_answer_at.
The private Rust callbacks operate on live plan values, writes and session
loans. The group K frame handles the cutoffs, delivery phases and
refusals. The scratch adapter still services the visitor, effects and
typed settlement in Rust, so data.rs remains partial. This is a dependency
gap. No compiler defect inferred.

## Native development configuration

An additional run with the development feature enables SSR. It passed
100 tests in each arm. The same two tests fail during setup in both.
In engine/core-engine/src/development/mod.rs the clipboard writer
fallback in compiled_for_test requires cfg(not(exact_native)). The
native run fails before the clipboard drain.

```
engine/core-engine/src/development/tests.rs:84:68
implement missing format-7 constructs: {"command.copyText": 2}
engine/core-engine/src/development/tests.rs:137:68
implement missing format-7 constructs: {"command.copyText": 2, "command.writeText": 1, "modules.send": 1}
```

The cases are authored_tests_record_committed_clipboard_text_in_order
and clipboard_package_writes_share_the_committed_command_order. The
native flag is required for tests/local_modules.rs. The portable check
uses the same Rust cases with RUSTFLAGS cleared in a separate run.
Both portable cases passed on stock Rust and with the adapter. Both
traces include ce_take_clipboard_writes. This rules out a difference in
the observed clipboard command order for those portable inputs.
