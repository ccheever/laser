# Contract difftest port study

## Seeded streams

The stream is one editable word. The high half of the 128-bit product
uses four 32-bit limb products. No new primitive or heap is needed.
Release mode determines the arithmetic for out-of-domain integer ranges
and weight totals. The slice API requires a nonempty collection. A zero
bound consumes no word. The replay compares an additional draw after
the compound operations to catch hidden changes in progress. It covers
all default seeds from tests/gen.rs and src/gen/tests.rs at the RNG
boundary. This alone gives no coverage of generator source or scripts.

[Evidence](evidence.json) records the three execution arms and Wasm.
The first mutation sweep missed two empty-slice preconditions and one
singleton boundary. The ABI guard now checks all four cases, including
the state after rejection. A requires clause using !=0 failed the Lean
loop cutpoint. Expressing the same domain as >0 passed.

[Raw pairs](oracle/bench.txt) measure one million below calls with a
changing bound and checksum, optimized for both languages. One warmup
pair precedes nine alternating pairs. Compare median elapsed ns and
process peak RSS. Rust measured 1.95 ms, K 4.75 ms. Both reached 1536 KiB.
This includes one FFI call per K sample. Neither kernel allocates. The
shared host, active builds and range of Rust times make the magnitude
uncertain. This measures a kernel only and gives no replacement evidence.

No Exact3 stand-in is needed for rng.rs. Follow the frozen layout for
subsequent modules. Full comparison, process and command handling remain
with Rust and other assigned writers.
