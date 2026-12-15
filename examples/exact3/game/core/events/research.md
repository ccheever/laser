# Events port study

Primary microbenchmark selected before measuring is development topic
reservation. Alternate optimized Rust and K calls over identical UTF-8
topics, including early and late mismatches. Compare every checksum,
print elapsed nanoseconds for each batch, and count live input bytes and
per-call heap allocation. This is a boundary baseline only.

The prefix replay captures the actual Rust calls with a shadowing test
module. The original implementation supplies every answer. A single
byte mutation in the final slash fails parity. Cargo on this host places
transitive artifacts in per-crate directories. Reading the JSON artifact
paths fixes rustc E0463 when linking the test program.

[Raw baseline](oracle/baseline.csv) covers 600,000 calls per sample,
58 bytes of string literals and zero dynamic bytes per call in both
bodies by inspection. K took 1.82–1.92 ms including the generated
binding, Rust 1.28–1.63 ms. These are shared-host samples. No claim
of parity or isolated algorithm cost follows.

The second replay harvests input_tags through the crate's Data API.
The logical slot harness compiles the original private contacts module
against the public Pointer type and a matching primary tuple with its
derived Data implementation. It compares all bytes before and after each
transition, visibility and lookup. K validates ordered unique live slots,
retains the original anchor and owner on moves, and compacts on release.
The shared data text source already in base/join provides UTF-8 and copy.
The general Data protocol is specialized locally to the event layouts.

The admission harness wraps the original private method in a disposable
copy. It only records the incoming and outgoing vectors and the size of
the decoded argument prefix. In the first trace, 967 admissions matched
natively and in Wasm, including fault injections. Deduplication left
586 small admissions for three-arm replay. Large frames up to the
8,192-message case run through both target ABIs. The work bound tests
remain in the Rust suite. Admission indexes immutable packet offsets in
borrowed scratch. K owns grouping, ordering, suppression, retention and
publication length. Rust still holds decoded objects across the ABI.

## State and validation

The input adapter uses one K transaction for every tick. Scratch rows
hold class, player, payload offset, auxiliary offset and flags. Previous
and current held bits distinguish a released key from a tap during
pause. Immutable bytes supply strings, coordinates and messages. The
retained queue is copied once. Each message and sample is compared in
order. An unpublishable candidate returns a zero length. Cancellation
of a candidate only requires dropping the borrowed scratch. Committed
payload handles use batch generations. A generation exhausted at the
u32 maximum retires the store.

The save operation recognizes legacy version 3 and the current optional
move/anchor tail. The hash operation frames body bytes for the surrounding
hasher. Validating press names uses a 256-entry scratch table per player,
with exact byte comparisons. K performs the tick decision and all input
fault branches in its scope. History and queue still inject their own
faults. The work counters describe semantic rows and comparisons. They
exclude transporting the frame and repeating Data encoding across the ABI.
Full frames scale with retained bytes, including ticks without due events.
The sorted insertion representation can move many rows for reverse-order
keys. No integrated speed claim follows from the prefix timing.

A first integration with the save path exceeded the content test's
allocation bound. The original failure was "header mutation 56 allocated
129 times, past the fixed bound of 128". Inline scratch for small sections
and short circuiting delivery checks avoid that extra work on normal loads.

## Tags and private inputs

The input_tags case directly calls the Data implementation generated for
InputKind. Merely running the suite with a K admission adapter leaves
those calls on the Rust side. In the integration copy the derive now asks
K for each tag by variant name, and selects a constructor using a K guard.
This leaves the Rust type and its field codecs intact. The saved variant
ids still come from the static schema. The isolated vectors retain the
original derive and record both names and bytes.

The extra oracle unit test reaches private save, hash and validation
operations in the scratch crate. Its inputs include old version 3,
moves out of order, omission of the moves digest, missing and duplicate
anchors, a stale tick, repeated names and 255 through 257 distinct names.
The digest path compares actual SipHash output using the unchanged
game/data implementation in the lead's base. The adapter still asks the
Rust Hasher to append bytes into the outer simulation hash.
