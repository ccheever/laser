# Column solver experiments

The first slice uses the real intrinsic factory at the Rust pin. The harness
recreates both child counts and restart choices from tests/intrinsic.rs,
then adds empty, zero-credit and seeded spanning cases. The 206 single-step
answers agree across all three builds. Inverting the span bit fails replay.
This establishes the one-step transition given a cursor. End-to-end cursor
retention still requires the adapter. The caller supplies four words,
and the transition allocates no heap.

The layout API shared definitions, core files and its unit snapshot are
copied unchanged. The current compiler accepts sibling integer records
but LaBudget and LaMinMaxSizes live among nested records and sums, so use
the API's join order. There is no block port in this checkout. Graph,
style, solver and metric requests will be explicit dependency boundaries.
The layout_graph and directory examples guide the use of indexed storage.
No source was copied from those trials.

Baseline workload planned before measurement is the charged admission
scan of 64 children with one credit per step. Pair release runs with the
same result checks, alternate order and report process peak RSS separately.
