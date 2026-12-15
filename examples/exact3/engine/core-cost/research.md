# Core cost port observations

The first slice uses the unmodified grid module at its original binary64
width. Fractional units necessarily fit a signed 64-bit truncation.
Adjacent integers give exact dyadic bounds, so this needs no floor,
ceil or fract library calls. Signed zero, NaN and infinities matter.
Fourteen three-arm tests passed and the inverted integral guard failed.
No heap is needed for classification. Whole-scene comparison and the
Rust call boundary have separate costs. Shipping Rust remains in place.

## Sources and baseline

Snapshot 005 supplies strict UTF-8 validation, search and decimal support.
engine/cost supplies its byte writers and law. The modules list joins
unmodified files because ec_put and ec_uint are private. Each source step
validates before writing. Press replaces the first occurrence, all other
modes require exactly one. The harness includes the pinned source unchanged.
Two grid mutations survived until a zero core against NaN and a saturated
integer against infinity exercised the finite guard. baseline.txt records
process peaks (including startup) and raw timings for the initial grid
corpus before those two extra cases. Both loops allocate only the common
input array before timing. Timings include the generated ABI on the K side.

## Drivers and judgment

The host adapter forwards the ordered effect requests to the real generic
Engine, including consecutive and repeated turns. K selects the work and
bracket sequence. Host closures still bracket composite operations, collect
sample state, project typed scene sides and format diagnostics. These are
partial ports. Cargo's cache can reuse one workspace's library for another
one with the same name and older sources. The adapter now has a distinct
feature and the oracle uses a separate Cargo unit. Discard earlier results
from before this separation.

The observer builds a second copy of tests/judge.rs as an example to
intercept both judge callbacks, keeping the real crate unchanged. Its
27 distinct four-size groups give ordered bracket errors. Pilot compares
the error class, size and attempt. The native adapter also compares text
and duplicates, including floating ratios. The bulk bound specializes
the Rust power of twelve to exponent one because each adjacent ratio is
exactly ten. No general power function is needed. The Rust Notes match
runs against a recorder as well as both actual engines. The recorder
checks order and payload selection. The engine run checks lines, URLs
and frame verdicts. Pilot checks body fingerprints through ten rows,
native replay extends to ten thousand. Hash collisions remain possible.

## Frames, build products and platform

K rebuilds a raw-id lookup from the previous history, walks the new tree
in preorder, rejects repeated/missing nodes, and only publishes the new
length on success. A second map indexes the current items. The adapter
still allocates the backing vectors, reconstructs the ordinal map for
generic scene projection and formats Debug values. K rewrites embedded
references, mergesorts UTF-8 lines by index, finds differences, selects
the first worst coordinate and supplies the seven points per axis. The
host still traverses control origins and queries the snapshots. A separate
Linux probe removes the macOS guard from a copy of the two comparison
tests to exercise both branches. The original files stay untouched.

The driver selects a raw take/apply/ack sequence for phase memory
observations. Creating a Sample and cloning frames there would add an
unrelated peak. A K transition also distinguishes unsupported instruction
extraction from unmetered phases. The real process counter and the
LayoutDriver future stay in the host. A launch with the baseline argument
exercises the immediate return only. Host executable layout, launch
instructions and the release size policy are unmeasured.

The build requests all eight products by stem, source and transformation.
The real Contract compiler, path resolver, plan codec and link emitter
remain dependencies in the harness. K does not implement a replacement
plan compiler. At the merge the core-link K port supplied an image scan
only. No corresponding callable emit, DYNAMIC admission, Plan::decode of
these assets, CoreEngine product factory or Snapshot::hit is used from K.
These opaque operations are requested from stock dependencies. In
particular, lib.rs retains decode, admission, compile_path, public Rust
const selection and host construction. All such rows stay partial.

## Failure evidence

The ignored table suite fails on both paths at the pin. The Notes
one-row reply runs 810, 8,010 and 80,010 bindings at 100, 1,000 and
10,000 rows. It compares 60 through 60,000 keys instead of four.
The other failure precedes the crate call. The test seeks the row loop
without the colon in the checked-in Rows fixture. The command keeps this
failure, compares the emitted counter lines, and returns nonzero. No
counter bound, fixture or test in the reference was changed.
