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

Disabling the leading split passed all 68 initial differential tests.
The balancing case can move the limit above the leading margin. Added
19, 20, 21 and 100 pixel offsets at a fixed 20 pixel limit. The last three
now fail the mutation with work mismatch 113 in all three builds. Added
a spanner response and a paragraph cut. The 73 bounded frame replays
together with 206 admission steps and two private tests passed, as did
111 groups of percentage vectors. Each of the 339,480 gap results comes
from the private Rust Gap in a temporary stock build. The source of the
crate stays unchanged. Exact-layout's percentage is opaque in Rust.
The shim supplies its whole amount and remainder. The joined K percentage
service also supplies the answer at both ends of each count sweep.
The newer layout snapshot supplies overflow clipping and anonymous keys.

Repeated positioning and retained parents warranted another test. In the
initial comparison, the Rust frame trace was 12,828 bytes and the adapter
trace 13,484. The mismatch began at the length of the first frame. The
adapter allocated an unnecessary replacement and the old record lacked
a loan of the retained parent's children. K now compares ordered identities
and offsets before replacement. The revised trace including these loans
is identical at 13,156 bytes. Depth fixtures from 62 through 65 also agree.

The new private refusal suite initially reported
`FAIL test_lc_refuse_149: pilot=Ok(118)` with both native results 118.
This test reports one plus the unexpected tag. The input's default scroll
height caused the earlier refusal 117. The corrected input represents
absent scroll data and a saturated band start. The check still requires
149. The expanded tests include the defensive spanner check after row
completion, although ordinary admission already filters those displays.
