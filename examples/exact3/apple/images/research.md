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
