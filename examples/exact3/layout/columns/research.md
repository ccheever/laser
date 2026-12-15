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

The second build verifies 466 sites with 158 residual checks. It adds
gap arithmetic, track fitting, edge propagation, scope checks, iterative
candidate and piece traversals. The stack is a K arena and the graph is a
breadth-first snapshot. A native build caught a C keyword collision on the
inline field. The initial differential replay still covers admission only.

At the frame integration checkpoint all 22 crate tests including the five
hourly cases passed through the owner. The first run exposed an unresolved
floor_f64 call. Native results included 3 instead of 130 and 1 instead of
2147483647. lc_floor uses the available saturating conversion. The hourly
anchor test then caught the document offset being added twice
(36000, 40320 instead of 36000, 960). The frame now stores the local
anchor coordinates from the containing fragment. The compiler note
WORKAROUNDS items 02, 05 and 11 also apply here.

The first adapter intentionally still projects several compound style
conditions. The coverage table keeps the corresponding paths partial.
The newly available block schema and bands code are vendored unchanged.
Bands is independent of this solver. The geometry, lines and positioning
services in the block plan are still absent.

The separate observer compiles against the stock and substituted factory.
It wraps the integration test questions and stores projected style, geometry,
frame responses, work deltas, publications and record bytes in order.
The unmodified test binaries are a separate gate. The observer saw 10,178
frames and 181,878 polls including three supplemental cases (seed 0x5c19,
repeated edits and a relative inset). Both native traces were identical.
The in-language differential samples 67 bounded frames including edits,
the broken avoid rule, leading margins, RTL and forced breaks. It stops
at external positioning questions. Native comparison covers the rest.
