# Browser device

The browser owns JS objects, promise scheduling, GPU handles and method
execution. The K session owns the outstanding request, creation sequence,
canvas selection, refusal text and debug stale-write switch. The host
retains the arguments and completes one requested action at a time. The
executor owns generation, loss, attachments, queues and recovery.

| Rust public item | K counterpart and owner |
|---|---|
| lib.rs browser module, WebDevice | wb_start, wb_complete drive one browser operation per exclusive session. The module is wasm32 only. |
| make | K probes navigator and GPU, requests device creation and optional attachment on surface zero. |
| recover, attach, resize, detach | K requests executor operations, selecting canvas type and preserving errors for retry. |
| adapter | wb_key supplies the ordered property names. K stops on the first failed get or set. |
| lost, generation, pending | K requests the loss promise, generation or pending state. The host returns the value. |
| submit | wb_submit decodes, formats malformed-frame errors and repairs only debug WriteBuffer generation fields before handoff. |
| poll | wb_poll encodes the executor's ordered replies. |
| destroy, fail_recovery_once, seed_queue_order, seed_excess_upload, seed_loss_guard, uploaded | K requests the corresponding debug operation and the host supplies the result. |
| seed_stale_handle | K latches the session switch until disposal. |
| fixture, fixture_surface | wf_case, wf_scene_at in the vendored K fixture own acceptance recordings. |

Run `./check.sh` with the port environment and RUST_TREE set to Exact3.
The benchmark alternates optimized Rust and K decoding and re-encoding of the
reply corpus, checking matching outputs. The native Rust test uses
exact-gpu-device directly. A codec pass gives no live browser evidence.

## Boundary and tests

Operation 1 starts creation. Requests 1 and 2 read navigator and GPU,
3 opens a device, 4 selects a canvas, 5 and 6 attach it. Operations 7,
8 and 9 recover, resize and detach. Requests 10 through 12 project
adapter information. Operations 13 through 22 request the loss promise,
generation, pending state, destruction, recovery fault, queue fault,
upload fault, stale-write mode, loss guard and upload count. The host
retains arguments for the duration of one operation. Complete the exact
outstanding request with 0 on success, 1 on error or 2 for a missing
property. An unexpected completion leaves the request outstanding.
A canceled future drops the local operation and unpublished device.

K returns status 90 for an existing host exception, 91 for absent
WebGPU, 92 for a refused canvas and 93 for a protocol error. wb_message
renders local errors. wb_submit returns a device decode code on failure,
with text from wb_refusal. Only success lends a typed frame to the
executor. wb_replies reads the native test format. wb_poll emits the
browser subset. Rust retains the wasm-bindgen surface, typed translations,
backing memory, awaits and actual WgpuDevice. The module gate stays Rust.
[Research](research.md) lists the missing live coverage.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE. For a source export set EXACT3_PIN. Use the pinned Rust and
its wasm32-unknown-unknown target, Python 3, Clang with Wasm support
and Node. Run `./check.sh` to refresh [evidence](evidence.json).
It runs Cargo offline and locked in scratch, checks the oracle, runs
Laser on three builds, verifies with Lean, links and runs the two Wasm
fixture exports, tests the adapter and rejects the stored mutations.
Run `./check.sh bench` for the eight [timing pairs](oracle/bench.csv).
Use build or replay without RUST_TREE. Repeat the fault samples with
`kmutate browser.lsrk --root . --seed 17 --run './check.sh replay'` and
the same command on codec.lsrk.

Scaffolding counts exclude generated bindings. The Rust harness takes
29 lines plus 390 for browser doubles and probes. The generator has
119 lines and the benchmark 31. Rust adapter sources take 257 lines for
the driver, 6 for linking and 187 for the vendored device projection
templates before selection. K replay has 825 request lines, 919 reply
lines and 22 private test lines. Check and integration scripts take 288
Python lines, compiler capture 8, Node 44 and the shell entry 4.
