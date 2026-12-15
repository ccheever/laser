# Color port observations

The hue slice matched 32,768 Rust returns bit for bit. Removing equality
from the longer arc's nonpositive branch failed test_color_hue_arcs in
all three arms. Lean approved 4/4 sites with that test included. K owns
the adjustment, with no allocations. This tiny check says little about
mixing cost. The baseline below will measure a complete path.

## Recovered build failures

The stock workspace command failed offline with
`failed to get ibex-bc as a dependency of package exact-js-ibex` and
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
oracle/reference.py copies both unchanged crates and extracts their lock
entries plus libm and the workspace release profile. This ran 22 tests.
The initial archive build failed with `ar: illegal option -- D` and
`ar rcsD failed (exit status: 1)`. Compile the emitted C directly.
A standalone link first failed with `Unknown attribute kind (105)`
(LLVM 22 Rust bitcode versus Apple LLVM 21). Using Rust thin LTO as in
the release profile resolved it.

The copied keyword dispatch from examples/color checks full spellings
after the hash. All 148 lower-case, upper-case and suffixed variants
matched Rust parse. The shorter comparison path uses immutable literal
data and no per-key allocation. The first red test failed after changing
its low byte. Full parse including UTF-8 checks is a separate step.

## Parsing and printing

K takes the binary64 path of the local [decimal reader](decimal.lsrk),
copied and prefixed from examples/decimal for exact-num::parse_f64.
[Formatting](format.lsrk) implements the used exact-num::js operation
with exact integer margins and shortest round-to-even digits. This
reuses the reader's limb operations. The stack cost replaces Rust
strings and vectors. The mixed-percent repair checks finite scaling
then uses zero as a valid numeric token. Only acceptance is observable.
The unchanged trial supplied syntax, tables, matrix and blend kernels.
Profile metadata, UTF-8 checks, result assembly and message selection
now live here. The K parser rejected a test literal with
`invalid lowered Beam [LSR0001] expected ')'; found 'e'` (integer
mantissa). The decimal spelling 0.000000001 works.

Seven native tests passed in three arms. The oracle matched 331 fixtures,
10,000 seeded insertions, the 12 profile rows and 2,048 random triples
including number spelling. These samples do not establish all ties.

## Conversion checkpoint

K owns the transfer and math steps. The cube root uses integer midpoint
comparisons. Other transcendental reductions follow the pinned libm
0.2.16 algorithms with their original notices in LIBM-LICENSE.txt.
All 30,000 math probes and 2,048 triples across 18 spaces and 15 mix
spaces matched. Fourteen K tests passed in all three arms, Lean approved
1,339 of 1,555 sites. A first Lean attempt failed at the reverse sum
in the large-angle reducer. Passing the loop size resolved that check
(see the lane BLOCKERS.md). Named record arguments still require order.

## Revised evidence order

After the coordinator update, oracle/harvest.py instruments calls in a
scratch copy of the tests. It links the unmodified released crate for
public answers. Four private matrix tables and the private number and
PQ probes are extracted from the pin to observe otherwise hidden results.
The original assertions still execute. Length-framed vectors keep order,
duplicates, text and binary64 bits with canonical NaNs. Each test emits a
named boundary after its calls. The independent integration run uses the
original test source byte for byte.

## Replay

The earlier restatement covered only 12 of 22 groups, so the test file
is recorded as replayed. The matrix check retains its private determinant
comparison and also compares each coefficient against the Rust tables.
The first replay reported 76/111 passed, including
`FAIL test_color_vectors_8: pilot=Ok(1) arm1=\x60test_color_vectors_8 1 0\x60 arm2=\x60test_color_vectors_8 1 0\x60`.
Empty diagnostic strings exposed a bounds trap in the comparison helper.
Checking both lengths and comparing bytes by index gave 112/112 including
the borrowed-storage test. Wasm first reported `undefined symbol: __multi3`
three times. Using u32 for the 24-bit digits removed it. The loop
cutpoint and linker reproducers are in the lane's BLOCKERS.md.

The merged exact-num snapshot replaces both local decimal implementations
and supplies UTF-8 validation. The unchanged vendored source is identified
by vendor/num/SNAPSHOT. No numbered base snapshot was needed.
