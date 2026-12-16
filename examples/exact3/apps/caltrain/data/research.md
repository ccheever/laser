# Single train progress

The first slice used base snapshot 002 for UTF-8 where needed. Check the Rust
answer first, then time 10,000 calls per arm in alternating order. Pair zero
warms the code. Record elapsed nanoseconds and joint process peak RSS on Linux.
Storage is borrowed and the K function allocates no heap. This comparison
includes the ABI but excludes setup and cannot establish integrated parity.

## Whole schedule

The vendored seam includes canvas transport but does not bind the Rust
DataSource and Context2d interfaces. The local
value.lsrk and wire.lsrk provide a typed
value transport. The host converts Value trees and invokes canvas methods.
K validates fields, assigns all reply storage, owns error precedence and
computes train ordering in a fixed 192-slot workspace. A short output is
unpublished. The adapter exposes the original station constants as Rust
constants. No build reads production Rust to generate the schedule.

The oracle hashes typed query bytes including nested order and compares
the complete map trace. A digest collision is possible. The first draw
comparison failed 3 of 109 because the oracle scaled already byte-valued
colors by 255. Reading the raw operands fixed it. An early Wasm build failed on laser_f64_fmod. The joined unit now
uses the shared libm kernels for truncation, remainder, sine, cosine
and inverse sine. The previous series implementation was removed.
The oracle compares primitive results and distance bits with locked
libm 0.2.16. Integrated queries and draws still use the unchanged app.
The platform probe reports sample count, different answers and maximum
ULP distance for each function in evidence.json. On Linux 1,118 of 18,001
distance results differed from portable libm by one to five ULPs. At
(-19.9, -121) to (37.3947, -122.0763) the native Rust result ended in
df90 and the portable result in df91. This difference is measured
separately as PORTING requires. No tolerance is used in the K tests.

The timeline has separate cursors for unique refresh times and visible
departures. A one millisecond increment may round to the same value.
A private test supplies an exhausted train list. Rust div_euclid vectors
cover negative fractions and exact days, where the original timeline
projection could conceal a day calculation error.

For the final baseline the Rust arm receives a one-row board and the K arm
receives the same board encoded in the adapter's input format. The timed
call includes board traversal on both sides. Encoding and construction
are outside the sample. Compare median paired costs after the warmup and
the observed range of ratios. There is no shipping replacement decision.

## Integration boundary

The gate regenerates every vector through the native adapter. The typed
wire format carries the subset of plan values consumed by this app.
Its string lengths and collection offsets must fit u32. Values the app
cannot consume are represented by a nonmatching tag. Raw library inputs
are internal encodings from the adapter. The stand-alone build only
uses K and includes the unmodified snapshot 006 text helper.

The pinned compiler can import integer-only records. The private writer
has a boolean failure latch and crosses internal function boundaries.
The joined order keeps those calls private and avoids duplicate types.
A failed attempt publishes no output. See evidence.json for Lean totals
and benchmark samples in bench.csv. The speed data covers a single
operation, excludes setup and uses the joint process high-water mark.

## Additional checks

The generated Rust oracle compares one million nested boards with
malformed records, typed values, nonfinite numbers and time boundaries.
It additionally checks portable distance bits at 18,001 latitudes. The
first map run missed a malformed station, now in the vectors. A wire
writer returning false after a successful number emission now fails a
private test. The timeline tests exercise negative dates, exhausted
pairs and simultaneous departures. Equivalent mutations are documented
in mutation-survivors.tsv.

A separate compiled adapter copy can return early from each method in
oracle/early.tsv. Its inactive control must match every reference vector.
One return is activated per process. A changed vector or a failed Rust
assertion rejects the fault. The check records the individual outcomes.
This checks the listed entry points. Other adapter branches may still
escape. The generated inputs sample the named operations only.

## Unicode audit

The all-scalar comparison against the pinned Rust toolchain rejected
snapshot 002 at U+A7DD. It emitted EA 9F 9D instead of C9 B7. The search
path now uses unchanged base snapshot 006 and an exact-size private test
covers this mapping. The generator compares lowercase output for every
Unicode scalar on each run.

## Archived replay

I ran the check on Linux x86-64 from a git archive with Rust 1.100.1
and Laser 2f0700f0. The standalone build passed with RUST_TREE unset.
I did not test a macOS host. The benchmark reports peak child RSS in
KiB, including any larger footprint before exec. It uses Python resource
usage and normalizes the macOS byte count.

The native comparison matched 1,000,000 train boards, 1,000,000 queries
and 18,001 distances. The lowercase check matched all 1,112,064 Unicode
scalars.
The guard tests exercise the maximum u32 count and its successor.
The check caught all 7 attempted early returns after the control
reproduced the reference. A separate generated C test unit recorded
entry into all 39 application functions. Entry counts cannot establish
that every branch ran.

For portable queries only the distance primitive in the reference
is redirected to locked Rust libm. The new vectors check missing and
mistyped fields, error order and coordinate limits.

## Results at the pin

At compiler 3214567e the three native arms and Wasm each passed
303 tests. All 20 seeded mutations failed parity. The
adapter matched 293 reference vectors, plus two `#adapter` lines that
only the adapter prints. All 7,748 adapter invocations in the probe were
answered by K. The main K unit has 456 sites approved by Lean and 194
residual sites. Under 335a4d45 it had 455 and 195, with the same
source.

The paired timings below were measured at compiler 2f0700f0 and were not
repeated in this round.

In pairs 1 through 9 the Rust median was 48,463 ns per batch
and the K median was 573,652 ns. The median paired K/Rust
ratio was 11.81, with observed range 10.70 to 82.49. The joint peak
was 9,984 KiB. Timings include FFI and shared-machine noise. This small
sample has no independent noise control or per-arm memory breakdown.
K was slower. Shipping Rust remains in place.

## Sampled mutations

kmutate sampled every condition and arithmetic fault and 30 constants in
each of the 7 K files, seed 2. Of 681 sampled changes, 642 were
refused at once and 39 survived. None timed out. After the added
vectors and tests, 22 of the survivors are refused on recheck. The
other 17 preserve behavior for the reasons in mutation-survivors.tsv.
oracle/rechecked.tsv has each outcome. These are samples. They cannot
establish full branch coverage.

A strict comparison preserves input order on ties. The nine-station
query at (16.505399501226634, -180) places San Francisco before 22nd
Street at exactly the same distance. The changed comparator reversed them.
