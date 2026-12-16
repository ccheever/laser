# Driver comparison

The layout slice extracts the two private match expressions verbatim from
the pinned Rust driver. Its miniature input types let incomplete measurements
reach the same error paths. This alone does not exercise the resident.
The comparison uses 16 fixed and 24 seeded cases with exact f64 bit inputs.
The point and box predicates need no heap in K. The input vector in the
Rust harness models an existing answer and must be prepared before timing.
