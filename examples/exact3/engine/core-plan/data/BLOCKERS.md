# Session data

## Friction

The initial shell outage was resolved before the implementation.

* For Landing and TerminalCarry I wanted a typed, lifetime-bound loan
  to a shared allocation, with explicit retain and release across turns.
  I use u32 loan ids and separate short-lived slices. A slice in a
  record fails with LSR1001 as shown below. The integer alone cannot
  keep a Rust allocation alive.
* For State::run and visit_due_bounded I wanted an effect-checked
  callable with a borrowed session and a typed result. A function
  field was rejected. K instead resolves a RunLink or returns a command
  and waits for a tagged reply. The mounted caller still owns invocation.
* For scheduled write collection I wanted an ordered map of slot id
  to retained value. I used two arenas of u32, a checked live prefix
  and provider value handles. A failed append may have grown the
  backing arena. Reads and the next append must use the unpublished
  capacity separately from the visible prefix. Tests cover that reuse.

## Live payload loans and session callbacks

The remaining source rows require typed access to one mounted Session.
See engine/core-plan/NEEDS.md for the status of the graph, evaluator,
typed values and renderer. The group cannot install a replacement for
the session, provider Book or shared value layout.

On compiler update 7, run `laser check loan.lsrk` on this file.

```
record CpDataHold:
	values: Slice[u32]
```


```
check loan.lsrk: FAILED (0.16 ms, 1 diags, 0/0 checks deleted)
  [LSR1001] Error line 1:1 (0..18): record `CpDataHold` field `values` stores a second-class view type (violates Law 1/2)
    hint: Keep the storage separate. For a slice, store an offset and length as integers, then check them against the original storage when borrowing again.
```

Rust Landing borrows two Items allocations. Session::resource_asked
returns a borrowed slice held by the book. TerminalCarry retains a
PlanRef, actual values and surface sample beyond a single call. The
Rust owner still has to supply live identity, equivalent/conforms and
release operations. K uses indices and synchronous replies as directed.
A session-wide typed value provider with stable identities is needed.
A copy of a list has a different identity even if its items compare equal.

On the same build, run `laser check callback.lsrk` on this file.

```
record CpDataLink:
	run: fn(u32) -> bool
```

```
callback.lsrk: K line 2: expected one typed field per line
```

State::run, RegionOccurrences, visit_due_bounded and the settlement
closure are late-bound calls. Use the shared RunLink and command rows
for K, retaining actual callback invocation in the adapter. This leaves
the session-dependent parts of data, delivered, guards and scheduled
waiting on the mounted caller. The terminal mount also needs the
shared plan lifetime across all holders. A stored foreign callback
would require a lifetime and effect contract. No compiler change is
needed for ordinary static calls.

## Integration failure at the pin

The unmodified stock cargo test for exact-core-plan failed.

```
test app_and_declared_fixture_plans ... FAILED
census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
```

No census update is in scope. Preserve both ledgers and the original exit.

## Remaining ownership by path

The provider boundaries are documented in the lead's PLAN.md, NEEDS.md,
SEAMS.tsv and LEAD-NOTES.md. The K tables in this group can carry loan
indices. The provider must supply the corresponding objects, implement
the loan and accept the same identities on commit and release.

* **data.rs** needs the issuing Book's capability lookup and transfer
  of live, cancelled and consumed tickets, the session's mutable
  Bindings and Candidate, evaluator Scope and Turn. A copied book
  cannot enforce one drain or stage a rollback on the original graph.
* **delivered.rs** needs allocation-preserving Items loans and the
  original region program, scope and Kept callback. Decode, conformance,
  row visits, graph changes and the returned occurrence objects still
  use those providers. Statically selected Rust function pointers
  include the const link constructors.
* **guards.rs** needs the mounted rule Step arrays, a live Image over
  changes, its evaluator, settled resource set and a writable router
  loan. K selects the visits and outcomes. Routes still transforms the
  candidate, and the session owns the eventual graph store.
* **scheduled.rs** needs a session loan that can disarm and invoke,
  settle a queue head, call timers and return to the current visitor.
  The journal owns slot identities and ordered writes. First values
  still require the provider's clone, comparison and release across
  those calls. The adapter currently asserts successful ABI transfer
  and has no mapping for independent K arena exhaustion to CoreFault.
* **terminal_reload.rs** needs typed retain and release for values,
  surface samples, ticket ids and one shared PlanRef payload. The
  published PlanRef table still has external Arc holders. Mount and
  all holders must agree before the old allocation can be retired.
  Session boot and report construction are still in Rust.

These are blockers for completing the source rows even if the census
ledger is updated upstream. No compiler or reference tree was changed.

## Owner module names

A scratch build named data-owner.lsrk failed with the message
`native K build: expected a named .lsrk module and valid identifiers`.
The owner's K identifier was already valid. Use the lead's underscore
form for filenames as well. A diagnostic naming the invalid path
would make it easier to distinguish a filename issue from a bad
owner or symbol prefix.
