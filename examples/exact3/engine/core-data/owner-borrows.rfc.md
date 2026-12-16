# Lending a row from a native owner

**Type:** RFC
**Status:** Draft for research
**Systems:** Language, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15
**Related:** LLP 0042

## Why the read needs a lifetime

[observed] The Book interface lends slices of linked host, terminal and
viewport IDs. K owns all three indexes. The Rust binding must also keep
an immutable copy of each returned slice. The smaller case in the lane's
repro/owner_view.lsrk fails with “a borrowed slice cannot escape an
owner method”. This is a useful restriction for an ordinary transient
view. The caller needs a persistent owner as the unique lifetime root.

## Proposed experiment

[inferred] Start with a read-only native method lending one contiguous
range of scalar elements. Require a single owner root, checked bounds and
an immutable session loan. Generate a Rust method whose result lifetime
is that of the session borrow. Keep the session storage immovable while
the loan exists. A safe binding must prevent an alias through a second
handle from growing, clearing, moving or destroying that slot. A raw C
client would need a checked release protocol for the same reason.
For a first experiment, require exclusive session access throughout the
loan and reject nested calls. Leave mutable fields and Wasm memory
growth outside that experiment.

## Acceptance test

[inferred] Compare returning 0, 1, 64 and 4096 row IDs with the current
copy path and Rust's original slice. Check bytes, time and peak live
memory across many Book reads. Reject access after release, double
release, slot reuse and attempted mutation or destruction during the
loan. Exercise the current copy fallback and retain it when the caller
cannot supply a stable owner. A slice of IDs alone cannot replace the
shared Value or an externally editable map.
