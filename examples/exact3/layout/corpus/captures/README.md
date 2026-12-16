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

## What crosses the boundary

The K library owns the tape lengths and offsets, session state, error
precedence and the decision to accept or reject a paired read. The index
has four u64 words per record in LcCapture order. Development spans index
the frame tape. Held-out spans point into the caller's file bytes. A
positive parse_both result gives the length of the UTF-8 diagnostic, zero
publishes both sets and a negative result discards all output. Capacity
failure is -1. The caller must clear the draft or retry with more space.
Script and observation bytes are borrowed inputs to each digest.

The session state array stores job, sequence, operation, first, count
and expected in that order. lc_captures_reply advances the corresponding
shared operation or returns 255 for an invalid completion. The file
operations use the shared files module's codes 10 through 13 for write,
rename, cleanup and completion. Browser startup and paired reads use
the shared session codes and read operation 5. Private names start
with lcc_. The copies under vendor/shared are unchanged.

The Rust adapter retains pipe and file handles, PID, environment, clock,
process calls, filesystem primitives and the Rust form of I/O and startup
diagnostics. It transfers Node, Frame and Vec values, picks the requested
set from load_both, and drives the record and validation loops. It creates
the capture directory, sequences the two calls to atomic_write, retains
the browser handles, and joins the final diagnostics. The original Rust
constants stay available to Rust callers. Test-only free-form Value requests
and conversion of the Value already passed to frame use serde_json.
Normal capture and computed-style messages go through K. None of the
Rust code under oracle counts towards implementation coverage.

## Running the checks

From this directory use the pinned environment described in PORTING.md
with RUST_TREE pointing at the reference. The full command rebuilds
oracle vectors, checks their exact bytes, runs replay and Lean builds,
compares runtime observations, challenges the replay with mutations and
checks the original tests in two workspaces. It also compares synthetic
capture and recapture commands in private workspaces. Only those commands
and the separate pipe probes see a scripted child. A matched upstream
failure has its own exit code in evidence.json and leaves rung3.passed false.
A new failure or a different diagnostic fails the comparison.

```sh
./check.sh
./check.sh bench
./check.sh joined
./check.sh replay
./check.sh challenge
./oracle/sweep.sh paths operations store protocol batches browser parse captures documents rows
```

The optional joined command builds the full corpus manifest, reads all
19,000 rows through the combined Wasm library using its default stack,
and records the results in oracle/portable.json.

The separate kmutate sample uses seed 1186 with four faults per source.
It returns a nonzero exit for a survivor. The sample and explanation
are in oracle/mutation-sample.tsv and mutation-survivors.tsv. The replay
uses the full 24,000-word test index, so its Wasm build reserves a 1 MiB
stack. The production library builds with the default stack.

## Size

The ten local implementation files contain 1,172 K lines. The group has
809 lines of Rust adapter code in oracle/adapter.rs, browser.rs, store.rs
and adapter/*.rs, plus 31 injected lines from the lead's geometry adapter
and its import. The remaining 1,781 lines under oracle are test drivers,
probes, overlay setup and K replay helpers. These physical counts exclude
generated bindings, fixtures, vendor copies, the shared group driver and
the linked styles, generator and frames adapters.
