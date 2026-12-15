# Apple image companion

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop
**Author:** Codex
**Date:** 2026-12-15

## Consumer exports

[observed] The [paired baseline](oracle/baseline.json) uses the real snapshot
input. Each round times 100 transformations with a fresh returned String,
rotating the order of shipping Rust, K with its Rust binding and a repeat
of Rust. Compare paired elapsed times after a warmup, retain all samples.
Median times were 5.57 ms Rust and 16.05 ms K. All pairs regressed.
The range includes host load. Process peak RSS in separate runs includes
startup and code. It cannot isolate heap cost. No integrated timing claim.

[observed] The generator borrows a UTF-8 slice, normalizes into one arena,
indexes names by span in another and writes into a lent buffer. Both arenas
die on return. The high word distinguishes success, diagnostics and resource
failure. Short outputs are unpublished until retry. The host binding
adds a copy and validation. Rust uses a BTreeSet, K scans preceding names.
Large symbol counts can therefore cost quadratic work. This is a baseline.
Use the shared base snapshot 006 validator unchanged. The build helper
links separately from the Rust library. The embedded tests supply the
missing and duplicated anchors. See [evidence](evidence.json).

[inferred] Keep K unchanged for this step. Byte loans suffice for the
normalization pass. Try indexing names and measuring boundary copies in
the integrated optimization pass. No proposed language change. The lane
brief disallows reviewers, so all three seats remain open.

## Build protocol

[observed] The K build step emits the same three watch directives and
three files as the original build executable. The host uses ordinary
Rust file operations and propagates I/O failure immediately. A failed
completion cannot advance. The adapter stages a string between read and
write. The export measurements above cover the transformation only.
Filesystem time and memory are unmeasured. No syntax change proposed.

## Scene and queue

[observed] The original scene_bridge.rs probe exercises both enum maps,
accessible projection, a live first publication, a repeated take, wrong
session, stale generation and revision, acknowledgment and reuse. See
[the vectors](oracle/runtime.tsv). Private K tests cover refused
completion, retained credit, pairing gates, inserted and removed sizes,
wrap and failed growth. A dedicated native owner uses the same arena
functions as the portable tests. Compiler-generated owner bindings
allocate the session shell. K owns slot identifiers and the dimension
index. A Rust Vec holds opaque engine events by slot until released.
The K owner retains high-water capacity until destruction.

[observed] The image projection uses typed field transfers between the
two Rust scene variants. K selects accessible values and remaps the
two ordinals around Image at 6. K rejects nonfinite floats where the
original JSON conversion would fail. The adapter enumerates tables
and builds typed Rust destinations. This remains a mixed projection.
The separate consumer implementation in apple/src is still Rust.

[inferred] A caller-lent state block permits explicit completion and
rollback without moving an engine borrow across the ABI. The ten words
cost 80 bytes per scene before native arena storage. This does not
establish integrated allocation cost or a speed comparison. The
sorted dimension map has linear movement on out-of-order insertion.
Keep the reference. No syntax change proposed. See BLOCKERS.md in
the lane workspace for the host import reproducer.

## Integration timing rule

[inferred] Measure the full-queue scroll test as a second workload.
Use 11 paired samples after a warmup, rotate K, original Rust and
a repeated Rust control. Compare paired median elapsed changes and
their range. Retain every wall time and process peak RSS. Both versions
compile the crate with rustc -O. Cargo supplies the same test-profile
dependencies. Results include process startup, the engine, fixture
compilation, publication and the checking code. These costs preclude
a parity claim for individual decisions.

## Session and entry checkpoint

[observed] K now decides reservation, front disposition, retry, drain,
turn and report verdicts. The adapter transfers engine payloads, delegates
captured operations and makes Rust records from validated spans. K chooses
diagnostics for image errors. Rust retains the private construction stamp,
callbacks, ABI and dependency errors. Five initial surviving session
mutations concerned ordinary, nested and shown text. Explicit tests of
all three and unknown generation now reject those mutations. The
[negative integration](oracle/integration.py) returns refusal directly
instead of entering the K scroll step. The unmodified scroll-end test
fails as required. Native input order remains unverified.

[observed] In [the paired run](oracle/paired.json), 100 exports took a
median 5.76 ms in Rust and 15.97 ms via K. The paired median change was
+173.7% (range +79.6% to +198.5%). The integrated trial had a paired
median change of −6.6% (range −46.4% to +27.0%) and a Rust repeat
change of −9.8% (range −40.9% to +81.0%). Median integrated process
peak RSS was 42,631,168 bytes in Rust and 42,041,344 bytes through the
mixed adapter. The control spread overwhelms the apparent difference.
No performance substitution is justified.
