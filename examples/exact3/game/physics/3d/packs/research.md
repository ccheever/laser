# Four-lane contacts

The K call consumes four lanes of compact gathered state and returns
the next state. It uses a natural point index for live impulses and
friction and the prepared permutation for the two normal stages. Its
slot map repeats the last point of short rows. Unused lanes receive
the first row's indices and no active points. Whole-pack eligibility
and the active and singleton masks are published separately. The
ordinary and reassociated right sides are distinct operations because
the original tests deliberately seed the latter as a fault.

The Rust projection keeps the two stride-limited storage records in
the calling solver and transposes them to a temporary K argument. K
performs preparation, held response, velocity and impulse updates,
capture, bounce, load and push selection and writeback. It uses the
vendored pc_below predicate for the speed bound. The returned state
is projected back before another operation can see the pack. Every
active lane reads both endpoints before any body is written. No
heap allocation is required by this K call. This is a scalar
implementation of the four lane transitions. SIMD throughput remains
unmeasured.

The comparison reuses the pinned Mix generator and group constructor.
It checks both normal passes, fault seeds, the inactive masks, longest
arms, ordered pushes, capture eligibility, every active response flag,
support gaps, approach, both impulses and both velocities. Additional
inputs include non-unit normals, a lone enabled equation with a capped
bias, hard defaults, out-of-order and repeated passes, and prefilled
inactive slots. The transient record copies in the longer replay
exceeded the default Wasm stack. Only the test link uses 512 KiB.

The original test-only shadow uses the independent Rust scalar path.
K writes the shadow comparison words and normalizes signed zeros and
NaNs in that view. A short destination or support loan returns zero.
The longest complete comparison needs 199 words, derived from 31
fixed words and 42 per point. The Rust checker retains control of
the operation walk and the body and drift hooks. The adapter shares
the field conversions from rows/oracle/adapter/row.rs. The projection
retains the Rust declarations and test modules byte for byte.

Run `./packs/check.sh integrated` for native and Wasm checks including
the ignored generated series and physics-hulls. The standalone
`./packs/check.sh` runs the differential evidence and all fault seeds.
The first three mutation sweeps used 197 vectors, the last used 213.
Of 160 trials, 140 were refused with no timeouts. The 250-case suite
now detects the other 17 behavioral changes. Three equivalent edits
are in mutation-survivors.tsv.
