# Session hosts

## Candidate creation

The eight reference traces in oracle/candidate.tsv come from compiling
the original replay.rs against a deterministic carrier and temporary
directory double. The trace ends before a successful directory moves
to the verifier. The full error from a failed mkdir is OS-specific, so
the vector records its origin. The driver forwards that error unchanged.
The first run passed ten cases on native, forced checks, Pilot and wasm.
A deleted cleanup and a wrong epoch comparison each failed the replay.

The candidate has one outstanding request. It retains the original error
stage during close. Directory creation and removal and carrier callbacks
remain platform operations. A cancelled acquisition still owns the
returned resource until close. No source from directory.lsrk or
layout_graph.lsrk was needed for this sequence.

## Baseline protocol

Measure checkpoint digest updates over the same rotating journal inputs
in optimized Rust and K. Alternate order, compare final checksums and
report raw elapsed nanoseconds. Both borrow the input bytes and update
one u64 without heap growth. Include process peak memory and an
identical Rust control. This measures a kernel, not a session.
