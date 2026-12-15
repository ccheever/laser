# Android window

The session lends viewport samples to the window owner. K chooses
keyboard placement, safe insets, the reporting gap, fold segments
and the host actions for opening or restoring a window. The engine
retains geometry, navigation state and the application directory.

`ah_window_url_named` names a rejected URL without retaining its
path. Begin at state zero with 65 writable bytes. Pass the same
loan between chunks. States 1 through 64 count the retained scheme,
65 denotes a longer scheme. A result of 256 plus the byte count
publishes the name. A short loan returns all ones. The final chunk
can be empty. Only a colon after a valid ASCII scheme publishes
that scheme. Invalid input publishes the standard refusal label.

The geometry input uses raw f32 words in viewport width, height,
font, top, right, bottom, left and keyboard order. Two more words
select the keyboard policy and safe placement. The result selects
no resize, a simple resize or a placed resize. Its nine output
words give the viewport and edges followed by padding and gap.
Folds use width, height, dual and horizontal flags and two start
and span pairs. The output follows the 25 words of ViewportFold.
Rust handles calls to the engine and the loader, snapshots, app
registration, boot errors and construction of the final error string.
The K action flags request default route, insets, kept answers and
saved navigation on open. For later calls they request acceptance,
pumping and error publication. A failed open ends the sequence
before any saved navigation is restored.

The stock tests share ten refused URLs, including the negative
naming controls. The adapter runs the same inputs through K at
the direct call, failed boot and failed navigation. Trace tag 2
stores an exact repeat count, a 4096-byte block and the remaining
bytes. K consumes every block. The input type is Rust str, so the
seeded comparison generates valid strings with invalid schemes.
It also splits inside UTF-8. Each generated input is tested in one
piece and across two calls. The history supplement calls the pinned
hostless helper only. The ignored APK case still requires a device.

The implementation is 127 K lines. The 155 K lines of replay, ten
shell lines, 137 Python lines for setup and substitution, 28 Rust
adapter lines, 50 shared Rust loan lines and 237 Rust lines for
capture, boundary cases and generation are scaffolding.

Run `./window/check.sh` for the capture, replacement, replay,
directed edits and review. Use `audit` for a fresh mechanical
sample or `bench` for the three timing arms. The mechanical
sample refused 80 of 82 edits. Both survivors use the scalar
loop in place of some or all repeated-word skips. The signed-zero
case found in the initial sample now rejects a strict comparison.

The [group check](evidence.json) passed 93 reference tests, 92
replacement tests, 64 distinct cases in eight three-arm tests and
Wasm, a million generated URLs, nine bypass faults and 16 directed
changes. Both Rust runs skipped the history APK and the predictive
Back JVM case. The latter is covered separately in the host report.
