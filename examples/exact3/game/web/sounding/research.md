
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
The previous adapter exited unsuccessfully on these failures. The runner now saves per-binary counts even if a
later executable fails. The million generated hex comparisons use the
Rust filtering expression and native K alone. The three-build tests
cover the committed fixture and the two sidecar controls separately.

The exact same optimized K adapter binary subsequently passed all four
quiet cases in 111.28 s, with the original 60 s watchdog per case.
The unchanged optimized Rust reference also passed all four cases in 104.69 s. A subsequent serial run of all eight existing adapter test binaries passed 54 checks and kept the one device test ignored.

## Ordered sound events

frame.lsrk imports numeric SoundEvent, SoundFrame and SourcePlacement
records. For each tick K produces the orbit and ordered actions with
their final gains and period in one call. A separate preflight covers
the panic condition before Drift can change World. The harness supplies
the overflow configuration it passes to rustc. The four combinations of
overflow checks and debug assertions are compared separately.

The frame sweep sampled 40 edits with seed 709 and two workers.
Thirty-nine failed the fast vectors. At line 30 the surviving <=
also assigns the gain for slot 5. The next statement unconditionally
replaces this value for slot 5 before publishing the row. Both lookups
are pure total functions. All other slots follow the same branch.
The native watchdog uses its original limit. If a binary fails, the
runner also executes the stock Cargo test binary, compares failed
test names and keeps both sets in evidence.

## Session exports

The example harness imports the original kept and rollback source files
as modules. It compares two independent real Web sessions initialized
the same way, both before and after making a world. The original example
runs on the first. On the second the K export mask selects the surface,
sounding_resume brackets Session::resume_live and Session::done, and
the unchanged Web Sound module supplies the hold, rewind and confirm
operations. For all 20 calls the runner compares the returned code and
full message bytes. The Rust Session is still responsible for the actual
checkpoint and the browser calls still require Rust macros. The two
example rows conservatively retain rung 1. This probe is native.

The initial fault harness used bad-suite.lsrk. With an imported record
module this name was invalid, yielding a rejected entry and zero failed
tests. The harness now generates bad_suite.lsrk and requires a failing
case for the seeded bank and page faults.

## Timed controls on the new compiler

The unchanged baseline failed the four Native Sound quiet cases
in 240.84 seconds. The stock executable failed the same four in
241.13 seconds. On the updated full run, the adapter failed all
four in 240.76 seconds. The stock control passed three and failed
seeded_three_storage_that_grows_in_a_burst_is_refused in a total of
207.41 seconds. The runner correctly returned failure for the mismatch.
All four errors said "the world's thread hangs". The subsequent serial
probe runs unchanged binaries and reports both results separately.

The isolated same-binary replay passed 54 cases with one device
case ignored. All four quiet cases passed with the adapter (93.90 s)
and stock Rust (95.83 s). There was no change to the test threads,
watchdog or binaries. The original failure remains in test_results
and whole_exit_code in evidence.json. The new serial_replay field
records the counts, failed names and hashes separately.
