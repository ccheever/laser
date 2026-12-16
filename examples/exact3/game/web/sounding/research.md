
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
At the first snapshot no web/sound or fixtures/drift implementation was available.
The bank writer is specific to the seven fixture sounds. Host export macros
remain Rust. This is a fixture port, not a replacement for the player.

Replacing the kind 2 branch with false survived the first sweep. The export
selection test now checks the store, rollback and unhooked combinations.
The rerun rejects the mutation. These checks cover selection only. Neither
WebAssembly module ownership nor a live device is established by this test.

## Schema and store

After the merge the web and store lanes supplied gw_export, gw_status
and gws_resume. The standalone example copies those files unchanged with
web's radix and byte dependencies. oracle/page.py selects intact declarations
using the upstream join convention. Schema inputs are the fixed InputEvent
and Args shapes, the command prefix, and 53 registered names and variants
from the pinned fixture. They are committed metadata. A new registration
requires updating the data. K converts the numeric IDs, writes names and
exports the six declarations. The example has no runtime metadata input.
The reference check builds the original example and compares every byte
before stdout's newline with the wasm32 result. Three builds additionally
check the hash, refusal on short capacity and store routing. A first JS
driver passed a slice as two arguments and got a zero length. Passing the
descriptor by address fixed the ABI call. The rollback macros still
require a web session and a web/sound implementation.

The initial native tests passed the 17 fixture cases and 31 dependent
cases before the quiet binary stopped the runner. The unmodified Rust
reference, a serial Rust repeat and the K adapter all failed the four
quiet cases with Error: "the world's thread hangs". These exercise
steady operation, early queue drop, growing storage and allocating a
Vec in the callback. The original 60-second limit remains in force.
The sound check now optimizes costly simulation and audio packages,
with debug assertions and overflow checking still enabled.

For 480,000 samples the seven-pair median was 37,842,875 ns for Rust and
68,005,250 ns for K. Both recorded zero allocated bytes.

## Final results

All 17 Sounding cases passed with the optimized dependencies. Native
Sound passed 19 heard cases, 12 output cases and two ring cases. The
device case is ignored upstream. All four quiet cases again returned
`Error: "the world's thread hangs"`. They took 240.92 s in the optimized
Rust reference and 241.57 s with K. An isolated adapter run of the
unseeded callback case used 1.61 s user CPU and 0.10 s system CPU
during 60.62 s elapsed. Contention could explain the watchdog. These
results do not establish the cause or rule out an independent defect.
The adapter exits unsuccessfully on these failures. The runner now saves per-binary counts even if a
later executable fails. The million generated hex comparisons use the
Rust filtering expression and native K alone. The three-build tests
cover the committed fixture and the two sidecar controls separately.

The exact same optimized K adapter binary subsequently passed all four
quiet cases in 111.28 s, with the original 60 s watchdog per case.
The unchanged optimized Rust reference also passed all four cases in 104.69 s. A subsequent serial run of all eight existing adapter test binaries passed 54 checks and kept the one device test ignored.
