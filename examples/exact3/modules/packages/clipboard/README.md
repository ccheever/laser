# Clipboard in Laser K

Experimental port of exact-pkg-clipboard. Keep shipping Rust. The table describes
the interface and intended ownership. See coverage.csv for the implemented subset.
K names use the prefix `clip_` below. Inputs are borrowed synchronously. Sizes
use u64 at host boundaries, indices use u32 and text uses UTF-8. A short output
loan is private scratch. Retry with more space before publishing. Discard it on
a trap. A synchronous host request has exactly one completion.

| Rust public items | K counterpart and owner |
|---|---|
| identity::PACKAGE_ID, WRITE_TEXT | identity, immutable package and operation bytes |
| MAX_CLIPBOARD_BYTES, MAX_DEPTH, ALLOWED_PNG_CHUNKS, ALLOWED_TAGS, DROP_BODY_TAGS | limit, depth, chunks, tags and dropped, K constants |
| SanitizeError (all variants), code | status, chunk detail and payload length, code. K selects first refusal |
| crc32_ieee, sanitize_png | crc, png. K owns checksum, chunk walk, validation and output prefix |
| sanitize_html, private plain_text | html, plain. K owns parser, nesting stack, entities and projected line breaks |
| ffi::ExactClipboardStatus (all variants), ALL, of, code | status ordinal and code. K names wire results |
| ffi::ExactClipboardBuffer {ptr,len}, exact_clipboard_buffer_free | buffer. Host holds and releases ABI storage, K decides release and reset |
| ffi::sanitize_html_bytes, sanitize_png_bytes, exact_clipboard_sanitize_html, exact_clipboard_sanitize_png, exact_clipboard_status_code | buffer, html, png, code. Host crosses raw pointers |
| Java_exact_modules_exact_1clipboard_ExactClipboardSanitizer_sanitizeHtml and _sanitizePng | same byte calls. JVM arrays and exception transport stay with JNI |
| schema | schema. K owns the ordered declaration. Caller receives ModuleSchema |
| ClipboardTempTracker::default, track, paths, discard, sweep_expired, destroy | tracker. K orders keys, replaces expiry and requests unlink. Host provides path storage and OS calls |
| ClipboardReducer, L1Reducer::initial_state, step | reduce. K selects current item, state publication, effects and errors. Session retains durable values |
| writer::Target, ClipboardWriter::open, begin, finish, Drop | writer. One isolated serial session owns request counter and pending id |
| exact_clipboard_writer_open, _begin, _finish, _close | apple, writer. K checks arguments, host owns opaque pointer lifetime |
| native::HostReply::{Done,Pending}, ClipboardNativeHost::new_real, new, edge, is_destroyed | host. Adapter owns injected trait object and typed Rust return storage |
| ClipboardEdge::read_text, write_text, write_html, write_png_spill, spill_accepted, discard_spill, sweep_expired_spills, destroy, is_destroyed | edge, spill, tracker. One edge owns item and spills. Host performs requested effects |
| RealClipboardEdge::new, spill_dir, last_html, spill_paths and ClipboardEdge implementation | edge, spill. Host supplies entropy, path and file operations. K controls retries and publication |
| ClipboardNativeHost::read_text, write_text, write_html, write_sanitized_png_spill | host, perform. K checks size before copy and stages work behind the external door |
| ClipboardNativeHost::pending_count, resume, take_resumed, take_unclaimed_wakes | wake, queue. K matches pending calls, leases and generations and orders continuations. Door owns admission, grants and leases |
| ClipboardNativeHost::sweep_expired_spills, destroy, run_canonical_scenario | tracker, host, scenario. K requests cleanup, release and calls in order |

## Evidence plan

Run `./check.sh` in the pinned environment with RUST_TREE pointing to Exact3.
Run `./check.sh bench` for seven alternating pairs after warmup of IEEE CRC-32
on the same 4 KiB input, including the native ABI call. Compare elapsed time
and peak process RSS, with matching checksums. No shipping decision uses this
baseline. The oracle and adapter are scaffolding and receive no port credit.
