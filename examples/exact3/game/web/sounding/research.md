
## Baseline protocol

Run ./check.sh bench for seven alternating pairs, elapsed nanoseconds
for a whole loop and cumulative heap allocation bytes in its Rust
allocator. Keep all samples including the first and check equal sums.
The K calls use stack or caller buffers. This excludes stack high water,
libraries and host process RSS. Compare the optimized source body with the
optimized generated ABI, including the call cost. Contention makes this
a smoke measurement only.
Workload is generation of the 480 signed PCM words of a click, repeated 1,000 times.

## Ownership and comparisons

K emits the complete audio bank and sidecar into borrowed buffers. It
computes PCM with explicit low-word wrapping and uses game/math's
libm-derived sine and cosine for the orbit. Its data digest and formatter
are copied from the game/math game-data snapshot. K returns a mask in play
order, followed by Hum edits. No K heap allocation is needed. The 1,220
tick differential folds cue sound IDs, changes in Hum and both raw
coordinates per block. The complete audio digest, both filter banks,
allocation and delivery histories are checked in the unmodified tests.
Hashes can collide. The Rust audio dependency decodes the bank, the host
registers the game and stores components, and Drift owns base motion.
The web/sound and fixtures/drift directories are missing from the K tree.
The bank writer is specific to the seven fixture sounds. Host export macros
remain Rust. This is a fixture port, not a replacement for the player.

Replacing the kind 2 branch with false survived the first sweep. The export
selection test now checks the store, rollback and unhooked combinations.
The rerun rejects the mutation. These checks cover selection only. Neither
WebAssembly module ownership nor a live device is established by this test.
