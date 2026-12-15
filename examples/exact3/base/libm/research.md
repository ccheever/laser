# Scalar math observations

The first-slice through debugging sections record the original macOS
experiments. For the current toolchain, portability policy, new vectors
and mutation results see [the audit response](AUDIT-RESPONSE.md).
The current oracle compares NaN class on every host and preserves
exact bits for all other values, including signed zeros.

## First slice

The 330 hypot vectors include split-square corrections. Dropping both
tails fails the replay. libm has no unit tests in hypot.rs. Laser approved
two of two sites. The kernel takes no heap storage. The workload for
the baseline is 262,144 fixed-seed hypot calls, paired elapsed nanoseconds
for Rust, K through the ABI and Rust noise control in rotating order.
The harness checks equal word sums after each round. The 6 MiB input
is allocated before the timer. Raw first run follows.

```
562958 812459 561291
559041 758875 562625
561875 757250 561583
558667 767792 558833
557084 766209 561375
561500 1013958 557917
713042 1024459 698834
770375 939958 637500
734375 974709 698250
```

K was slower in every pair. Keep Rust in production. Toolchain, ABI
and shared-machine noise remain part of this comparison.

## First eight functions

26/28 sites approved, two checked at runtime. The generic FMA code in
libm uses a double-width product, exponent alignment and sticky bits.
K uses two u64 words for both widths, explicit nearest-even packing and
ARM NaN selection. The default Rust oracle uses hardware FMADD. sqrt
uses K's corresponding scalar instruction. The native hypot comparison
used 2,080,768 bytes peak RSS including the generator and both routines
for 200 million pairs (zero differences). This excludes compiler memory.

## Integral operations and remainder

The first million seeded native words per function passed. A separate
edge set found a signaling NaN in powi with exponent one. Returning x
directly there preserves its bits. Both fmod widths implement libm's
significand reduction using bounded u64 shifts in place of the Rust
wide division optimization. The Wasm runtime needs no fmod import.

## Elementary functions

Adapted the game math turn, scalar and power files, the color trig
reduction, the wire pow kernel and motion expm1 from this checkout.
The shared names and raw-bit boundary are local. The color and wire
domains are narrower. Here signed powers handle infinities, underflow,
overflow and signed zero. The new binary exponent table is committed
in K, with the original FreeBSD notice. No build reads Rust constants.
Trial comparisons caught an exceptional case in atan2 and atan2f when
both inputs are NaNs. The release oracle chose the first parameter
among NaNs of equal signaling class. The K boundary follows that order.
The scratch adapter passed all 115 debug tests and 22 exact-color tests.

## Joined run

All 68 entries passed 23,145 distinct replay vectors in 219 tests.
Each mutant has a private copy of its entry, with unmodified dependencies.
Laser rejected all 68. The 4,943 calls captured with the original test
inputs include repeated calls and internal uses. Public inputs are deduplicated
after projecting to the declared argument widths. Inputs from generic tests
that use private helpers directly are also represented by explicit edges.
The generic tests themselves retain their private Rust code. Replaying an
input does not establish the status flags in libm's private support layer.

## Scope and ownership

The pin has explicit libm calls under color, engine, game, layout, motion,
sdui and text. There are 12 consuming crate manifests, counting game/math
once. Its unary macro forwards to libm through a metavariable, so searching
only for literal qualified names misses some f32 operations. Game math
enables force-soft-floats on test and Miri builds. The differential
oracle here uses the release default features on macOS arm64 throughout.
A platform's choice of NaN sign or source is observable in word space.
Bit parity on a different feature set or host needs a separate oracle.

The K implementation has no Exact3 dependency. Shared private helpers
include normalization and double-width significand operations in fused,
chunked reduction and NaN selection in remainder, scaling and split
arithmetic in power, and quadrant reduction across trig and single.
All coefficients and lookup tables ship with the K files. The ABI carries
the return bits only. Floating exception flags, errno and dynamic host
rounding modes are outside this interface.

The census includes adjacent-value operations in animation scheduling
and spatial bounds. Comparisons, classification, casts, serialization and
generic range checks such as clamp are outside the scalar math inventory.
The eight std-only pairs do not have a replaceable libm body in Rust.
They have direct word differential and mutation evidence at rung 2.
The other 60 entries have additional adapter evidence. This says nothing
about unused libm functions or about replacing the standard library.

## Debugging and evidence

The early atan2 run returned 7ff8000000000002 for the two arguments
7ff0000000000001 and 7ff0000000000002. Rust returned 7ff8000000000001.
One of a million binary64 and five of a million binary32 pairs disagreed
before the operand-order fix. For powi(7ff000000000002a, 1) the first
attempt returned 7ff800000000002a. Both regressions have direct cases.
The final replay covers reduction cutoffs and adjacent words, ties, zero
signs, special exponent transitions, tiny products, cancellation, both
classes of NaNs and the exceptional reduced cbrt inputs.

The original joined suite passed 34,489 distinct vectors in 312 tests across
native -O3, forced ASan/UBSan, Pilot and Wasm. It refused 76 seeded
entry mutations. A mutation per entry checks sensitivity to the named
edit. This is not exhaustive branch coverage. Lean approved 226 of 349
sites on each target, leaving 123 runtime checks. The test capture saw
5,199 calls. The scratch adapter passed 115 libm unit tests and a doctest
in debug mode, 44,588 raw public calls across 60 additional tests,
22 exact-color tests and 18 exact-game-math tests. The latter's ignored
release sqrt test passed all 2^32 words, allowing any two NaNs.

The stock release libm tests had one failure before any adaptation.
In math::support::big::tests::shr_u256_overflow at
src/math/support/big/tests.rs:275 the private u256 right shift by 256
returned MAX instead of ZERO. The original debug suite passes. This
release failure is outside the ported public entry points.

The installed LLD rejects this host's arm64e.x1 SDK TAPI stubs. On
Darwin the scratch clang launcher removes only the choice of LLD.
Compiler flags still disable contraction and fast math. I used explicit
u32 shift counts, typed f32 locals and little-endian byte strings to
represent replay words. This keeps signaling NaNs intact at the ABI.

The original timed native workload including allocated input and both
implementations peaked at 8,454,144 bytes RSS under /usr/bin/time -l.
The median of nine Rust/K/Rust rounds in that process was
932,750 / 1,153,375 / 931,208 ns. Each arm produced the same checksum
2309977667125742636. This is a shared-host baseline.

With NaN-class comparison the new nine-round benchmark on 262,144
hypot calls had medians of 1,125,250 / 1,380,584 / 1,083,958 ns and
checksum 2742366292879487983 in all arms. The benchmark now adds
the same sentinel for every NaN to make the checksum portable.
A separate run of the same driver under /usr/bin/time -l reported
8,486,912 bytes peak RSS. These runs overlapped other lane checks.
The Rust control medians differed from each other by about 4%.

The original macOS optimized differential compared every binary32 input
to the unmodified default libm::sqrtf with exact word equality. All
4,294,967,296 matched. The x86-64 audit saw the opposite
NaN sign on negative inputs. The current exhaustive differential
accepts any NaN pair and rejects NaN versus number.

## Second audit

The original guard probe for the third π/2 correction jumped from
17 bits of cancellation to more than 50. Both the original and a
shifted guard made the same decision on those inputs. For sin, consecutive inputs
0x411a817f1bf040a8 and 0x411a817f1bf040a9 lose 50 and 49 bits.
The two paths now have adjacent examples. The first sine result
changes by one ulp if K skips the third π/2 correction. The second
input tests the other side of the guard. See [Round 2](AUDIT-RESPONSE.md#round-2).

Restoring a Rust implementation can leave every value correct while
disconnecting the K code. To check the dependency separately from
the arithmetic, relink just the tests against a K library with
distinct finite marker values. Require each public entry to return
its marker for all replay inputs. Restoring the original Rust sources
must then fail every routing test. Use distinct Cargo targets for
these controls. Restored files can be older than cached build outputs.

## Pilot limit

The first 65,536 stream positions passed on Pilot for all 76 entries,
4,980,736 comparisons in addition to the distinct replay suite. The
CLI defaults to five million Pilot steps per test. With that budget,
summing the indices for one 200 million input test failed with

```
FAIL test_count: pilot=Err("Trap(FuelExhausted)") arm1=`test_count 0 1` arm2=`test_count 0 1`
```

The current compiler accepts `--pilot-fuel 200000000`. The same
counting test then passed in 15.615 seconds with zero fuel exhaustions.
That test contains no math calls or Rust comparisons.

The successful shards used 128 cases per test. The measured laser test
time of 505.283 seconds for eight shards per function projects to 17.8
days serially, excluding input generation and encoding. The remaining
199,934,464 positions per entry have no Pilot result. See the continuation
command in README.md. These timings are on a shared machine.
The other compiled targets stream inputs directly.

## Stream results

For each of 76 entries, optimized native, forced ASan/UBSan native and
Wasm matched all 200 million generated Rust results under the shared
NaN-class contract. That is 15.2 billion comparisons per target.
The log validator checks the compiler, Rust, host and K source hash,
counts, Wasm completions and contiguous Pilot ranges. The measurement
build uses a local socket pair to avoid small pipe writes.
The joined replay separately tests the final module on all four paths.
[Volume results](volume.json) give the seed, target counts, per-function
macOS differences and first counterexamples. The full command reruns the
same ranges in a single joined build.

On macOS arm64, 47 of 60 C comparisons showed at least one bit
difference. In eight of these, every difference was between two NaNs.
For hypot, 6,891,806 of 200 million pairs differed, including 6,818,544
after excluding pairs of NaNs. With hexadecimal inputs 40678c718fd5b782
and 3fbf0c7ae63ba27d the Rust result ends in cbe5 and the platform
result in cbe4. For cbrt the corresponding counts were 16,140,422 and
16,103,830. Both widths of sqrt and fma had zero differences. The
largest observed count was 60,452,502 for acosf. Results depend on
the input distribution. The platform command produced 60 rows on a
100,000-case local smoke run. The reviewer supplied the Linux x86-64 measurements
reproduced in README.md. The reviewer's Rust std method table and the
C-symbol run use distinct input sets.
