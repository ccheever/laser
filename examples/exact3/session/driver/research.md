# Driver comparison

The layout slice extracts the two private match expressions verbatim from
the pinned Rust driver. Its miniature input types let incomplete measurements
reach the same error paths. This alone does not exercise the resident.
The comparison uses 16 fixed and 24 seeded cases with exact f64 bit inputs.
The point and box predicates need no heap in K. The input vector in the
Rust harness models an existing answer and must be prepared before timing.

The first layout run in bench.json alternates the order of 350,000
calls to each implementation and repeats Rust for a control. Both use
a 1,680-byte input set and need no per-call heap storage. Results have
large scheduling outliers, including in the control. The median K
time exceeded Rust. The experiment includes the generated binding.
It says nothing about end-to-end timing.

The driver uses base snapshot 007 for UTF-8 decoding, comparisons,
whitespace, binary64 parsing and formatting. Two K examples informed
the arena and publication pattern. No example bodies were copied.
Imported request and result descriptors come directly from types.lsrk.
The launch group has not yet published its entry points. START, CLOSE
and JOIN therefore request the existing session provider in the adapter.
Checks supplies its actual K implementation and Contract formatter through
the joined archive. The synchronous host retains the original payload
objects and the generic reader return across calls.
