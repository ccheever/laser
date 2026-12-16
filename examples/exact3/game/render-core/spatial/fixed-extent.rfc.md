# Checked fixed extent loans for placement

Draft sub-RFC of [the spatial study](research.md) under LLP 0042.

## Question

Can a single successful range check give the compiler and the reader
a fixed extent for the rest of an exclusive edit? The current placement
writer checks a 21-word result and rc_store_box checks the six words
at offset 15 again. Some checks may already disappear in lowering.

## Experiment

Try a checked library window first. Validate the offset against the
length, then the extent against the remaining length. On refusal
return before any edit. For a successful loan prevent aliases, keep
the parent unavailable for the lifetime of the loan and return no
reference from the call. Keep the ABI, element type and index width.
If ordinary inlining leaves repeated checks, try a compiler rule
that carries a constant extent from this guard into the callee.
Keep all runtime checks that the verifier cannot discharge.

## Decision rule

Compare lengths 0, 20, 21 and 22 and an offset near the u32 limit.
Reject writes at index 6 of a six-word window and overlapping edit
loans. Compare raw output words, untouched sentinels, residual checks,
native and Wasm code size, stack, placement time and complete frame
cost against the current writer. Keep K unchanged unless the pattern
is common and benefits exceed a library-only version with the same
safety. No compiler trial or independent review ran in this lane.
