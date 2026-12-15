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
