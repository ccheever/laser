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
