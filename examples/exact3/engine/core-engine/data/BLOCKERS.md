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

## Runtime host update callback

The unfinished file is engine/core-engine/src/data.rs (1,495 lines).
The open callback in update_host_facts spans lines 1383–1409 (27 lines).
Rust accepts an arbitrary caller-supplied FnOnce over HostFacts. The
caller can move a value into it. Update 6 only specializes a private
operation with a statically named body. The missing capability is an
exportable, single-use callback with a borrowed environment. A direct
check of [the minimal example](repro/host_update.lsrk) reports

```
[LSR0105] Error line 3:1 (78..181): function parameters require a private function. Export a wrapper with a concrete target
```

The example reduces the mutable candidate to a word slice. Run
`$LASER check repro/host_update.lsrk` in the group. The check records
the diagnostic. K selects the candidate source and publication result.
Rust applies the open closure to the typed candidate. The closed
deferred and live clock visitors use statically selected K functions.

There is also a dependency gap. The real core-plan session supplies
run_due_at and deliver_answer_at, typed values, image keys and writes.
The session data group is open. K now owns visit_due_bounded locally
and uses the session's due and defer_due_mutation operations. The
remaining transaction and journal projection need the actual session
provider and plan values. The callback restriction alone does not
explain the entire partial row. No additional compiler issue is inferred.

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


## Friction with shared rows

`rows.as_mut_slice()` on a local FixedArray[CeSpan,16] and
`rows.as_slice().take(n)` failed with LSR0107, unknown method. The
caller now fills the array locally and lends rows.as_slice() with a
separate initialized count. A writable view and a bounded prefix of
record arrays would let the row builder live in a sibling module.

A direct build of header_batch.lsrk also reports LSR1003 on
FixedArray[CeSpan,16] because the declaration is imported. The
production join places the lead's declaration in the same file.
A three-module probe calls the actual row consumer with a borrowed
Slice[CeSpan] across the module boundary. That form works.

## Range of the storage loans

Both the packed message payloads and the header bridge use u32 byte
offsets. A concatenation larger than 4,294,967,295 bytes can exceed the
loan even on a native machine with room for separate Rust strings.
The adapter can fail its conversion or capacity assertion in that case.
No claim of R12 parity for such inputs is made. Larger loans would need
segmented storage or a wider slice ABI.
