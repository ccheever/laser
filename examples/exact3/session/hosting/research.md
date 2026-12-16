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

## Journal and host storage

Use base snapshot 007 for text, digits and the host writer closure.
The direct dependencies are exact-session-host lib and writer, its
engine model, and exact-session-api checkpoint. The host and session
API files have private helpers so joined/ points to the original vendor
bytes. Shared numeric rows hold points, wake registrations and chains.
The scoped index resolves all four key fields even in a one-bucket
table. Lookup of an actual reply additionally checks kind. The K row
loans grow outside a call, and the Rust-facing projection still owns
the original typed payloads and callback storage.

The first digest baseline in bench.json used 12 paired samples after
one warm-up. Median Rust, K and Rust control times were 1,258,042,
1,535,626 and 1,241,562 ns. The same process peaked at 1,638,400
bytes. Scheduler noise includes a 13 ms K sample. This provides no
evidence of parity or integrated application performance.
