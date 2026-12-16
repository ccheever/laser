# Clipboard in Laser K

Experimental port of exact-pkg-clipboard. Keep shipping Rust. The table describes
the interface and ownership. See [coverage.csv](coverage.csv) for the status of each Rust file.
K names use the prefix `clip_` below. Inputs are borrowed synchronously. Sizes
use u64 at host boundaries, indices use u32 and text uses UTF-8. A short output
loan is private scratch. Retry with more space before publishing. Discard it on
a trap. A synchronous host request has exactly one completion.

| Rust public items | K counterpart and owner |
|---|---|
| identity::PACKAGE_ID, WRITE_TEXT | identity, immutable package and operation bytes |
| MAX_CLIPBOARD_BYTES, MAX_DEPTH, ALLOWED_PNG_CHUNKS, ALLOWED_TAGS, DROP_BODY_TAGS | CLIP_LIMIT, CLIP_DEPTH, CLIP_CHUNKS, CLIP_TAGS and CLIP_DROP in K |
| SanitizeError (all variants), code | status, chunk detail and payload length, code. K selects first refusal |
| crc32_ieee, sanitize_png | crc, png. K owns checksum, chunk walk, validation and output prefix |
| sanitize_html, private plain_text | html, plain. K owns parser, nesting stack, entities and projected line breaks |
| ffi::ExactClipboardStatus (all variants), ALL, of, code | status ordinal and code. K names wire results |
| ffi::ExactClipboardBuffer {ptr,len}, exact_clipboard_buffer_free | buffer. Host holds and releases ABI storage, K decides release and reset |
| ffi::sanitize_html_bytes, sanitize_png_bytes, exact_clipboard_sanitize_html, exact_clipboard_sanitize_png, exact_clipboard_status_code | buffer, html, png, code. Host crosses raw pointers |
| Java_exact_modules_exact_1clipboard_ExactClipboardSanitizer_sanitizeHtml and _sanitizePng | bridge, exception and byte calls. JNI performs VM requests |
| schema | schema, declaration. K owns the declaration, JSON reader and scalar slots. Caller receives ModuleSchema |
| ClipboardTempTracker::default, track, paths, discard, sweep_expired, destroy | tracker, paths. K orders keys, replaces expiry and requests unlink. Host provides path storage and OS calls |
| ClipboardReducer, L1Reducer::initial_state, step | initial, declaration, op, text_action, reserve, check_numbers, reduce, publish. K selects current item, state publication, effects and errors. Session retains durable values |
| writer::Target, ClipboardWriter::open, begin, finish, Drop | writer_open, begin, finish, close_writer. One isolated serial session owns request counter and pending id |
| exact_clipboard_writer_open, _begin, _finish, _close | apple_target, apple, begin, finish, close_writer. K checks arguments, host owns opaque pointer lifetime |
| native::HostReply::{Done,Pending}, ClipboardNativeHost::new_real, new, edge, is_destroyed | host. Adapter owns injected trait object and typed Rust return storage |
| ClipboardEdge::read_text, write_text, write_html, write_png_spill, spill_accepted, discard_spill, sweep_expired_spills, destroy, is_destroyed | edge, spill, tracker. One edge owns item and spills. Host performs requested effects |
| RealClipboardEdge::new, spill_dir, last_html, spill_paths and ClipboardEdge implementation | edge, visible, session, filename, spill. Host supplies entropy, path and file operations. K controls retries and publication |
| ClipboardNativeHost::read_text, write_text, write_html, write_sanitized_png_spill | admit, arg, packet, host, message. K checks size before copy and stages work behind the external door |
| ClipboardNativeHost::pending_count, resume, take_resumed, take_unclaimed_wakes | count, wake, queue, transfer. K matches pending calls, leases and generations and orders continuations. Door owns admission, grants and leases |
| ClipboardNativeHost::sweep_expired_spills, destroy, run_canonical_scenario | tracker, destroy, scenario, scenario_result. K requests cleanup, release and calls in order |

## Build and boundary

The standalone source order is [order](order). It joins the local files with
unchanged Base 007 checksum, text, radix, ASCII and JSON reader, and the
module schema wire writer. Private records for tag offsets, path components
and queued packet fields stay local to the joined compilation unit. The build
checks every vendored Base file against the newest published snapshot in this
checkout. It needs no Rust sources. The vendored Door and Doubles files
document the adjacent interfaces. The Rust tests supply a live ModuleDoor and
the traits from those dependencies. K requests array conversion, dispatch,
publication and exception creation. The JNI shim transports arrays and
exceptions. The C shim holds allocations and lends raw input to the library
for the duration of a call.

A sanitizer returns a u64. The high word is zero on success or a wire status
from 1 through 10. Internal status 11 asks for a larger output loan. The low
word contains the length on success or four little-endian chunk bytes on type,
checksum and critical-chunk errors. The allocated C buffer belongs to the
caller until free. The shim initializes it before reading the input. A writer
checks size and pointers before making a slice. Its private door has a single
package and no external contenders. The native host instead borrows the
caller's shared door, which can queue or cancel work.

Deferred calls keep a tagged K descriptor and byte backing per request slot.
New wake pairs append to a FIFO owned by K. A late wake never transfers a
newer lease. K orders exclusive file creation, write, sync, close, tracking
and unlink. A staged PNG clears the current item only after the door accepts
the reply. K compares Unix path components directly on raw byte loans, keeps
an AVL tree of slots and deadlines and requests only the next handle along the
search path. Equal paths keep their first spelling. Discard unlinks the
supplied spelling, while sweeping uses the retained spelling. The host retains
opaque PathBuf handles in the slots selected by K. The shim performs file
operations, holds typed results and projects the Rust enums and JSON values.
See [research.md](research.md) for limits.

## Reproduction

Use the pinned compiler, Lean checker and Rust toolchain. Supply `LASER`,
`LASER_LEAN_CHECK`, `K_PIN`, `EXACT3_PIN` and a populated Cargo cache. The
driver needs Python 3, Node, clang, wasm-ld and kmutate. Set `RUST_TREE` to
the pinned Exact3 checkout or supply `EXACT3_BASE` as a fallback. The build
and mutation modes require neither. Supply private `CARGO_TARGET_DIR` and
`LASER_CACHE_DIR` directories or let the script use temporary storage. On
macOS the driver keeps a usable inherited `SDKROOT`. If lld rejects its TAPI
records, the driver tries installed Command Line Tools SDKs. Cargo runs
offline and locked. Only the disposable tree under the target directory
receives the overlay. Run modes sequentially.

The checkout stays read-only. The driver prints the output directory,
`$CARGO_TARGET_DIR/clipboard_audit`. A successful full run produces
`evidence.json` and `kmutate.tsv` there. The corresponding committed
files are snapshots from the reported run. The driver also compares the
coverage inventory with the reference files and counts newline bytes
as `wc -l` does.

* `./check.sh build` builds the native static library and wasm32 and runs
  Lean without reading the reference sources.
* `./check.sh` compares stock Rust with the committed vectors before
  running the K replays under native O3, forced-check ASan/UBSan, Pilot
  and Node wasm32. Each named fault must fail a test. The seeded Rust
  driver compares generated HTML, plain text, malformed UTF-8, PNG,
  checksums and raw Unix path pairs in process. The public driver repeats the byte corpus through
  the adapter, C ABI and JNI dispatch up to the VM request. It also checks
  valid and malformed serial writes against Rust UTF-8 conversion and the
  original writer.
* The full run compares the package and registry tests before and after
  installing the adapter. It also compares the adapter vector stream, runs
  the JNI-enabled package tests and compares a mixed tracker workload.
  Package tests run serially because two fixtures remove the same directory.
  The tracker driver reports median insertion times for 1,000 to 6,000
  descending paths. The tests check tree height, links and ordered results.
  Timing is informational.
* Each Laser test call names one file. The driver requires a complete
  version 2 report with exactly the expected test names and counts.
  An invalidated native run gets one retry with a one-hour timeout.
  A named mutation must fail a test in a complete run with exit code 1.
* A disposable build skips every invocation of one generated clipboard
  entry at a time. An affected test must pass normally and fail with
  exit code 101 when the entry is skipped. Traces establish which calls
  ran. Two controls discard K results and return the original Rust CRC
  and plain text. Both must be classified as accepted bypasses, which
  would fail the check if present in the adapter. Each CRC vector runs in
  its own test, both normally and with K skipped. At 64 and 65 bytes the
  controls also switch to Rust above the threshold, either skipping K
  entirely or discarding its answer. See [evidence.json](evidence.json).
* The normal check repeats a mutation sample when the file, its test
  inputs or its recorded outcomes change. The [per-file records](evidence.json)
  include the compiler pin used for each sample. A reused result keeps its
  original pin. PNG, CRC and tracker inputs have separate fingerprints.
  The shared corpus, private tests and wasm harness apply to every file.
  The full replay, named faults and Rust comparisons always run.
* `./check.sh mutate` repeats the independent kmutate sample on all local
  implementation files with seed 1, up to 40 candidates per file and two
  workers. Each copy joins the implementation with the committed corpus
  and private tests, builds with `--lean --dev --target=wasm32` and runs
  in Node. Build failures also count as refusals in this sample. See the
  [raw outcomes](oracle/kmutate.tsv) and [equivalence arguments](mutation-survivors.tsv).
* `./check.sh integrate` repeats the paired stock and adapter package runs
  and both registry and tracker runs. `./check.sh capture` writes a candidate
  `vectors.jsonl` in the output directory for comparison with the oracle.

## Baseline

Run `./check.sh bench` for seven alternating pairs after warmup of IEEE CRC-32
on the same 4 KiB input, including the native ABI call. Compare elapsed time
and peak process RSS, with matching checksums. The paired measurements
are written to `baseline.json` in the output directory. No shipping decision uses this
baseline. The oracle and adapter are scaffolding and receive no port credit.

## Source accounting

The local implementation has 1,082 K lines. Thirteen unchanged vendor files
add 1,582 lines. The excluded adapter has 1,451 Rust and 23 Python lines.
The remaining oracle has 1,110 Rust, 895 Python, 472 K test and helper, 12
JavaScript and 27 shell lines. The launcher adds 18 shell lines. These
counts exclude data, generated bindings and the three-line standalone
[arena compiler probe](repro/owned.lsrk).
