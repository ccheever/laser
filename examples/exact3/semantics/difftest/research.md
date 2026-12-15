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

## Records and loans

Shared DtRoot, DtCursor and DtFinding now use sibling imports. The build
joins the unchanged private declarations of exact-plan and exact-core to
consume PLAN_MAX_VALUE_DEPTH and CoreSlotId. The lead files need only
these parts of the upstream ports. Base snapshot 006 supplies validation,
Unicode word boundaries, hexadecimal digits and decimal printing. Vendor
copies are checked byte for byte. Plan columns borrow the wire order of
plan/observe. The projection preserves slots with owners and keeps every
derive and resource so K decides shadowing. No local foreign function
stand-in is used. Other groups vendor their own reachable dependencies.

The state lookup uses an explicit stack with the plan depth limit. The
census keeps sorted keys and a membership mask across observations.
A separate step function avoids a failed cutpoint proof on the combined
loop. The mirror keeps sorted slot rows, a compact byte buffer and
ordered child edges. Its property update can survive a later read error.
These modules build as one library. Its site totals include vendored
helpers once. They do not prove semantic agreement.
