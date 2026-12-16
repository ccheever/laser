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

## Shared interfaces and remaining ownership

The only unfinished file is engine/core-engine/src/data.rs (1,495 lines).
The lead's CeFactsUpdate protocol now covers update_host_facts at
lines 1383–1409. K controls callback consumption, settlement and the
right to publish. The host supplies the arbitrary FnOnce environment.
The direct export in [the reproducer](repro/host_update.lsrk) still
reports the diagnostic below on 3214567e. This restriction no longer
blocks the 27-line callback protocol.

```
[LSR0105] Error line 3:1 (78..181): function parameters require a private function. Export a wrapper with a concrete target
```

The remaining dependency is a typed session and payload interface.
SEAMS.tsv still lists Session, HostFacts, Session.update_host_facts,
Session.due and the API Turn payload as open. Rust provides due and
run_due_at, delivery and settlement receipts, host candidates, decoding,
image operations, typed writes and the contiguous Turn values. The
clock suffix is local to one drive. Other writers and global forgetting
need the engine's retained log. The lead requests are in NOTES.md.

## Full engine graph

At 03cc742837 the unmodified lead assembler fails before checking the
combined file. types.lsrk:284 declares a record and snapshot/mount.lsrk:9
declares an owner under the same name.

```
ValueError: CeProjection declared in types.lsrk and snapshot/mount.lsrk
```

The independent lead assembly for data and its declared dependencies
includes the shared files and passes laser check. The group runner
renames only the private snapshot owner in a scratch copy when both
declarations exist. The complete graph remains required. Neither
conflicting source belongs to this group.

## Subscription memory debt

The audited dense layout at resource index 3,000,000 required 6,000,002
u64 words, or 48,000,016 bytes, while Rust held 11 map entries. It also
narrowed usize before checking the lease. The adapter now lends pages of
64 triples, measured at 1,536 bytes of live page data for the same 11
entries in oracle/sparse.rs. That excludes Vec spare capacity. Retained
debt is the unused tail of the last page, capacity kept after clear and
linear lookup over published resources. A sparse high index no longer
expands storage by its magnitude.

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

Update 7 resolved the earlier LSR1003 on imported FixedArray[CeSpan,16]
and the missing mutable record array loan. The check now runs the
actual header batch as a sibling consumer and edits local arrays of
CeConditional. Forwarding an editable record slice to a read-only
helper gave LSR0105 (expected SlabView[CeConditional], found
Slice[CeConditional]). Passing the exclusive loan through the helper
works. A read-only reborrow would better express its use.

The shared conditional routines accept Arena[CeConditional]. The ABI
takes a row slice. To retain state across calls, K materializes the
live prefix in a local arena and copies it back on success. A slice
implementation from the lead would avoid this linear transfer.

## Range of the storage loans

Both the packed message payloads and the header bridge use u32 byte
offsets. A concatenation larger than 4,294,967,295 bytes can exceed the
loan even on a native machine with room for separate Rust strings.
The adapter can fail its conversion or capacity assertion in that case.
No claim of R12 parity for such inputs is made. Larger loans would need
segmented storage or a wider slice ABI.

## Lean count change in the isolated header client

The native row-import client went from 46 approved and 49 residual to
36 approved and 30 residual. Its support code includes kept.lsrk. The
old ce_data_keep_bind and ce_cancelled_work bodies at lines 23–58 of
the previous file moved to conditional_map.lsrk and the shared map.
The client no longer compiles those bodies. Restoring just the previous
kept.lsrk in scratch with compiler 3214567e produced 46 approvals out of
95 again. The decrease reflects the smaller input. The main library
includes the new map and grew from 220 to 275 and then 300 approvals per target.
