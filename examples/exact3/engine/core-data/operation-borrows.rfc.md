# Calling a borrowed operation during a K transaction

**Type:** RFC
**Status:** Draft for research
**Systems:** Language, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15
**Related:** LLP 0042

## Distinguishing the cases

[observed] repro/private_operation.lsrk checks with a named private
target. repro/root_reads.lsrk and repro/turn_entry.lsrk fail with
LSR0105 at the exported signature. Scope lookups may observe prior
reads. Turn issuance and cancellation mutate the existing transaction.
Replacing those calls with eager enumeration or an independent allocator
changes observable behavior. Built-in projectors already use tags.

## Proposed experiment

[inferred] Admit one nonescaping operation argument to a native export.
The generated binding carries a function and an exclusive context for
one call. Only the binding knows the context representation. The type
checker should reject storing the operation, returning it, or lending
the context twice. Borrowed arguments expire at callback return.
Translate a trap into an explicit failure result before crossing the
ABI. Prevent reentry to the owner while it is being edited. Require an
effect declaration before allowing the caller to certify no allocation.
An operation supplied at each invocation addresses Scope and Turn.
Persisting a caller-selected Project would require its own registration
lifetime or a caller-supplied operation on every projection.

## Acceptance test

[inferred] Compare ordered traces with a stateful Rust root visitor
for no join, a local join, a nonlocal join and early termination.
Inject a failing third issue after two cancellations. Compare both
the discarded draft and the next successful ticket with shipping Rust.
Measure a cheap operation and one that reads a large row, separating
dispatch time from data conversion. Reject designs that permit a
callback to retain the caller's session or to publish a failed draft.
