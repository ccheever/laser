# Browser sessions and capture files

Run `./check.sh` with the environment in PORTING.md. The differential uses
the original locked corpus binary modules in a scratch workspace. Use
`./check.sh bench` for the paired optimized 64-box frame codec workload.
Time repeated parse and render, include packing, allocation and destruction,
alternate Rust and K order over nine pairs and repeat Rust for noise.
Report elapsed nanoseconds and peak process RSS for each invocation.

## Interface and ownership

The table describes the target calls. See coverage.csv for what is exercised.
All names in the K column omit the common `lc_` prefix.

| Rust | K | Owner |
|---|---|---|
| Browser, Browser::start, start_for | browser_start_for, browser_session | K selects the legacy or current script, checks the greeting and advances the session. The host lends the child and pipe handles. |
| Browser::computed | browser_computed | K writes document and name arrays, then decodes rows of optional strings. |
| Browser::capture, capture_percent_calc, capture_candidates | browser_capture_candidates, browser_request | Document owns HTML. K checks counts and separates per-case gutter errors from fatal errors. Strict calls collect the first gutter error after validation. |
| frame | browser_frame | K indexes JSON, decodes and publishes one frame tape or an error. |
| Drop for Browser | browser_stop, browser_ack | K orders close before wait. The host executes each operation. |
| BATCH, SAMPLE_PER_FAMILY, ROTATIONS | LC_CAPTURES_BATCH, LC_CAPTURES_SAMPLE, LC_CAPTURES_ROTATIONS | K constants for chunking and wrapping. |
| Expected, Capture | LcCapture, captures_parse_both | The pair owns an ordered index and development frame words. Held-out entries refer only to digest bytes in the file. |
| data_path, path | captures_data_path, captures_path | K joins the manifest, data directory and set name. The host lends the root. |
| hex, is_digest | captures_hex, captures_is_digest | K owns SHA-256 truncation and lowercase validation. |
| document_digest, frames_digest | captures_document_digest, captures_frames_digest | K selects the fixture, host observation, document key and compared projection. |
| load_both, load, parse_both | captures_load, captures_parse_both | K requests both files, checks identity, seed order, generated document bindings and payloads before publication. |
| parse_frames | captures_parse_frames, captures_diagnostic | K owns numeric decoding, list storage and error order. |
| render_frames, compared | captures_render_frames | K emits either stored or compared text. |
| atomic_write | captures_atomic_write, file_complete | K requests staged write, rename and cleanup. The host supplies PID and I/O results. |
| record | captures_record | K owns batch selection and paired file assembly. The host executes requests. |
| sample, validate_sample | captures_sample, captures_validate_sample, captures_sample_drift | K owns rotation, comparison, ordered differences and family counts. |
| rotation | captures_rotation | K interprets the environment bytes. The host lends wall time and prints the result. |

Raw backing storage belongs to the caller. A negative writer result discards
the draft. No loan survives a call. A host error terminates publication and
the host releases the backing storage. Frame indices and rectangle offsets
use the geometry tape in PLAN.md. The packed adapter exists only for tests.
The original Rust tests and browser scripts remain unchanged.
