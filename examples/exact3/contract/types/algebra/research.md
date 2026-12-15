# Type algebra in K

**Type:** Research
**Status:** Draft
**Date:** 2026-12-15

## Design and measurement plan

Keep the private K logic free of Rust lifetimes. Lend a compact projection
of types and syntax, and use explicit requests when inference needs a
different owner. Validate against the original Rust module bodies and
check the unmodified tests through generated native bindings. Compare
deep and shallow checks in rotating triples of optimized Rust, its
repeat and the K adapter. Include projection and diagnostic rendering.
Measure allocation calls and requested bytes in a separate run. Preserve
all 21 timed triples and paired bootstrap intervals. Measure the enclosing
checker as well as its individual queries.

The lane forbids reviewers. Astra 6.3, Fable and Neon remain open.
No syntax change proposed before testing the fixed-width interface.

## Resolution and depth

The first two replacements passed 233 comparisons in 41 tests per arm,
including Wasm. The original 78 type tests and two analyzer tests pass
against both replacements together. K uses a field cursor and one parent
per shape. A back edge returns a refusal before publishing depths. The
Rust interface supplies rows for the existing stores and materializes
the measured table. Replacing the two BTreeMap projections with direct
shape indices is a candidate for the integrated performance pass.
The current check covers the depth guard at 64 and 65. The initial
mutation audit exposed unexercised exact-fit writes and two diagnostic
placeholders. No timing conclusion until the group benchmark.
