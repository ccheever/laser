# Display inspection study

[Observed] The initial carried-style pass used the style roster from the
schema disposition test, four boundary IDs and 32 deterministic random IDs.
One neighboring-ID mutation failed. The original release libraries here
contain LLVM 23 bitcode. Passing ThinLTO to rustc let Rust link it before
Apple's LLVM 21 linker. Native Laser tests use the platform linker on Darwin
because ld64.lld 21 rejected the SDK's arm64e.x1 TAPI architecture.

The paired [baseline](baseline.txt) counts six hits in 65,536 ID queries
on each side, with no working heap in either predicate. Eleven timed pairs
after warmup had medians of 33,875 ns Rust and 69,542 ns K. Combined peak RSS
was 2,031,616 bytes. Calls include Rust's black box and K's checked FFI.
The long tails on this shared host preclude a parity claim.

[Observed] Adding the plan scan and formatting raised this to 332 distinct
answers and 41 test functions. Skipped nodes, direct and nested strings,
the TextInput exception, all twelve edges and UTF-8 diagnostic text are in
the corpus. The test builds the projection from Rust rows including raw
instruction bytes. K walks the pinned plan layout and borrows the base
validator and radix formatter. The Rust boundary supplies storage and
interns the finite result dictionary for static Rust lifetimes. A short
output discards the dirty prefix. Input is a decoded plan, so this scan
cannot substitute for bytecode validation.

[Observed] A scratch observer at the display_in_scope boundary harvested 535
calls (206 distinct) from the unchanged crate tests. All 206 replayed on
the three Laser arms. The projection retains the other groups' instruction
order, component scopes and flow verdicts. K resolves the dependencies by
repeated scans. Its fixed point leaves cyclic inputs unavailable. In the
worst case this revisits each body once per dependency level. Slot order
is enforced separately. Pending frame paths are deduplicated by caller,
depth and remaining budget. Breadth-first traversal suffices because all
paths must agree and the callbacks are pure.

[Observed] Selection, grid, panel, offset and positioning functions joined
in scratch with the scope. All three assigned Rust modules were replaced
for the adapter run. The upstream census error persisted with identical
candidate bytes. Sibling groups still supply code walking, theme, catalogue,
layout callbacks, style parsing, region membership and literal semantics in
the Rust integration. These are projection inputs to this port.
