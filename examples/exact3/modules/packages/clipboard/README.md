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
| ClipboardTempTracker::default, track, paths, discard, sweep_expired, destroy | tracker. K orders keys, replaces expiry and requests unlink. Host provides path storage and OS calls |
| ClipboardReducer, L1Reducer::initial_state, step | initial, declaration, op, text_action, reserve, reduce, publish. K selects current item, state publication, effects and errors. Session retains durable values |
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
unchanged Base 005 checksum, text, radix, ASCII and JSON reader, and the module schema
wire writer. The private tag record contains a bool and stays local to the
joined compilation unit. No Exact3 source is needed to build the K library.
The vendored Door and Doubles files document the adjacent interfaces. The
Rust tests supply a live ModuleDoor and the traits from those dependencies.
K requests array conversion, dispatch, publication and exception creation.
The shim performs only pointer, storage and VM operations for these requests.

A sanitizer returns a u64. The high word is zero on success or a wire status
from 1 through 10. Internal status 11 asks for a larger output loan. The low
word contains the length on success or four little-endian chunk bytes on
type, checksum and critical-chunk errors. The allocated C buffer belongs to
the caller until free. The shim initializes it before reading the input.
A writer checks size and pointers before making a slice. Its private door
has a single package and no external contenders. The native host instead
borrows the caller's shared door, which can queue or cancel work.

Deferred calls keep a tagged K descriptor and byte backing per request slot. New
wake pairs append to a FIFO owned by K. A late wake never transfers a newer
lease. K orders exclusive file creation, write, sync, close, tracking and
unlink. A staged PNG clears the current item only after the door accepts
the reply. Paths are platform objects, retained by the host in K-selected
order. The shim performs file operations, holds typed results and projects
the Rust enums and JSON values. See [research.md](research.md) for limits.

## Reproduction

Supply LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, RUST_TREE, CARGO_TARGET_DIR,
LASER_CACHE_DIR and the pinned Rust toolchain. Use a populated Cargo cache,
Python 3, Node, clang, wasm-ld and kmutate. The lane environment also supports
the default Rust tree under LANE_ROOT. All Cargo commands are offline and
locked. The only tree receiving an overlay is a fresh scratch copy.

* `./check.sh build` builds and verifies just the library for native and wasm32.
* `./check.sh` checks the committed vectors against stock Rust, runs three-arm
  differential tests plus Wasm, exercises named mutations and a separate
  kmutate sample, then runs the unchanged package and registry suites through
  the adapter. It also compares the adapter vector stream with stock Rust and
  reruns the host suite with the JNI feature. The three package runs use one
  test thread because two original tests share and remove the same directory.
  The registry keeps its normal scheduling. A successful run writes
  [evidence.json](evidence.json).
* `./check.sh mutate` repeats the independent sample with the committed vectors.
  `./check.sh integrate` repeats the paired stock and adapter package runs and
  the adapter registry run. Use these diagnostic modes sequentially.
* `./check.sh capture` explicitly refreshes the stock vectors. The ordinary
  check compares them byte for byte without refreshing the expected output.

## Baseline

Run `./check.sh bench` for seven alternating pairs after warmup of IEEE CRC-32
on the same 4 KiB input, including the native ABI call. Compare elapsed time
and peak process RSS, with matching checksums. No shipping decision uses this
baseline. The oracle and adapter are scaffolding and receive no port credit.

## Source accounting

The local implementation has 754 K lines. Unchanged vendor snapshots add
1,278 lines. Excluded adapter scaffolding comprises 1,091 Rust and 26 Python
lines. The remaining oracle comprises 558 Rust, 380 Python, 146 private K
test, 12 JavaScript and 9 shell lines plus the 9-line check.sh. Counts
exclude data, generated bindings and the stock conditional JNI module.
