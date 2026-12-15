# Scalar math observations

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
