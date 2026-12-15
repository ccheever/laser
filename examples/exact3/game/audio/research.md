# Game audio port observations

## Reverse PCM

The inline reverse test supplies the six frames and both windows. The Rust
harness adds a deterministic LCG, capacities including zero, odd inputs,
overlong and empty reads, clear and reuse. Six traces matched on three
native arms and wasm32. Four independent changes failed with wrong answers.
Lean certified the module with 15 of 53 check sites approved. Bounds and
nonlinear arithmetic still carry checks. The two host buffers are sized by K.
The adapter allocates and drops them, so storage ownership remains partial.

The [raw pairs](oracle/paired.txt) time both release builds with 2,000
pushes of 1,024 frames and reads of 768 per sample, alternating first arm.
Both have 8,192 live ring payload bytes and 6,144 temporary result bytes,
excluding allocator overhead. The K bridge zeroes the output before use.
The range of the nine observations does not establish integrated parity.
The machine is shared and these are payload calculations, not RSS readings.

Build joins follow LLP 0040.001. The compiler's standalone imports do not
pass record parameters. Rustc must run inside game to select 1.100.1.
On Linux Clang 21 looks for wasm-ld-21. The driver links the existing
toolchain linker under that name in scratch.

## Commands, measurements and resonators

The overlay runs the original tests, including the full division grid, with
generated bindings compiled in an independent rlib. K operates on paired
u64 limbs, script-sized command rows, ordered places and the undo prefix.
The current host still lends allocations and translates public Rust values.
Math's shader expander consumes the pinned core sampling definitions. No
Rust track implementation is called by the generated K. Vendor copies are
unchanged from the local data, math and core directories. In particular, the
frozen core type file is not a second independently maintained schema.
Modal coefficients are transcribed from modal.rs. The host still exposes the
const preset slices and formats expectation text. The ledger's Rust view is
a mirror required by the borrowed slice API. K computes insertion position,
retention, projection and overflow. Storage and mirror costs remain.

## Wire and sound banks

A shared read/write cursor keeps the first error. For the wire codec the
adapter lends input and scratch rows, then publishes the decoded prefix.
The Rust tests for all three track forms and batch capacity reuse passed.
The bank keeps encoded prefix spans distinct from parameters. This matters
when a decoded default was explicitly present. The mixer can borrow the
same little-endian PCM without constructing Arc sample arrays. Repeated
enlargement on decode is still delegated to the bridge.
