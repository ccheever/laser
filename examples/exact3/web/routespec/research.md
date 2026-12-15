# Route specification study

The initial probe calls the original split_parts item in isolation on
patterns harvested from all three test sources plus edge and seeded cases.
The module is private. This does not yet show crate integration. The native
library and freestanding wasm32 each reported 74/122 approved sites with
dependencies. Six sites in the two route functions retain checks. The
three-arm run refused reversing leading slash recognition (76/147 passed).
The differential checks offsets as well as lengths, including empty tails.

The benchmark in baseline.txt includes output allocation on both sides.
The K path additionally validates incoming text and allocates a conservative
upper bound of two u32 words per possible part. Rust gets a valid str and
collects a Vec of borrowed strings. The combined benchmark and generated
comparison process peaked at 2326528 bytes RSS. This is not per-arm memory.
Scheduling noise is large and these observations establish no parity.
Base 006 provides UTF-8 validation. WebSpan imports directly from types.lsrk.
