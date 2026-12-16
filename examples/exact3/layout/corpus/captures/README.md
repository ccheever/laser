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
| Browser::request | browser_properties, browser_request, browser_value | K indexes declarations and writes the two request forms used in tests. It returns typed JSON events. Rust constructs Value objects. |
| Browser::computed | browser_computed | K writes document and name arrays, then decodes rows of optional strings. |
| Browser::capture, capture_percent_calc, capture_candidates | browser_capture_candidates, browser_request | Document owns HTML. K checks counts and separates per-case gutter errors from fatal errors. Strict calls collect the first gutter error after validation. |
| frame | browser_frame | K indexes JSON, decodes and publishes one frame tape or an error. |
| Drop for Browser | browser_close, browser_stop, browser_ack | K orders close before wait. The host executes each operation. |
| BATCH, SAMPLE_PER_FAMILY, ROTATIONS | LC_CAPTURES_BATCH, LC_CAPTURES_SAMPLE, LC_CAPTURES_ROTATIONS | K constants for chunking and wrapping. |
| Expected, Capture | LcCapture, captures_parse_both | The pair owns an ordered index and development frame words. Held-out entries refer only to digest bytes in the file. |
| data_path, path | captures_data_path, captures_path | K joins the manifest, data directory and set name. The host lends the root. |
| hex, is_digest | captures_hex, captures_is_digest | K owns SHA-256 truncation and lowercase validation. |
| document_digest, frames_digest | captures_document_digest, captures_frames_digest | K selects the fixture, host observation, document key and compared projection. |
| load_both, load, parse_both | captures_load, captures_parse_both | K requests both files, checks identity, seed order, generated document bindings and payloads before publication. |
| parse_frames | captures_parse_frames, captures_piece, captures_diagnostic | K owns numeric decoding, list storage and error order. |
| render_frames, compared | captures_render_frames | K emits either stored or compared text. |
| atomic_write | captures_atomic_write, file_complete | K requests staged write, rename and cleanup. The host supplies PID and I/O results. |
| record | captures_step, captures_issue, captures_seal | K owns batch selection and paired file assembly. The host executes requests. |
| sample, validate_sample | captures_sample, captures_step, captures_apply | K owns rotation, comparison, ordered differences and family counts. |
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

The field adapter forwards at most 256 fields and 65,536 bytes per call.
A single larger field goes through lc_captures_piece. Its ten u64 words
keep byte positions, numeric and list state and box flags between calls.
Fourteen i32 words hold the box, port and current rectangle. K emits a
channel and four coordinates for each rectangle and selects the range of
any bad part. Rust copies these events into the return type. The parser
never narrows the length of the entire line to u32. File pairs and JSON
messages still use the contiguous interfaces.

The session state array stores job, sequence, operation, first, count
and expected in that order. lc_captures_reply advances the corresponding
shared operation or returns 255 for an invalid completion. The file
operations use the shared files module's codes 10 through 13 for write,
rename, cleanup and completion. Browser startup and paired reads use
the shared session codes and read operation 5. Private names start
with lcc_. Shared frame, capture, message, session and file
operations come directly from the lead's modules.

K schedules record and validation with lc_captures_step. A sixteen-word
state starts with the shared command request. It selects a corpus, set,
browser slot and ordered seed batch. The host executes the requested
operation and returns its completion. K builds the request, rebases each
frame's rectangle lists, checks drift and reopens the serialized pair
before requesting publication. Each record command uses a private working
pair. Validation keeps three browser handles for the script versions.
See NOTES.md for the short digest path.

The host lends untyped storage, child handles, pipes, environment, clock,
PID and filesystem calls. It still constructs OS error messages, converts
Rust arguments and return values and retains the original load selector.
The adapter and test code under oracle do not count as K coverage.

## Running the checks

From this directory use the pinned environment described in PORTING.md
with RUST_TREE pointing at the reference. The full command rebuilds
oracle vectors, checks their exact bytes, runs replay and Lean builds,
compares runtime observations, challenges the replay with mutations and
checks the original tests in two workspaces. It also compares synthetic
capture and recapture commands in private workspaces. The pipe probes, private
CLI workspaces and separate rotation invocation use a scripted child.
After a full run, ./check.sh rotation repeats the unchanged ignored test
using the same LC_GATE_SLOT. See oracle/rotation.json for the synthetic
record and the source hashes. A matched upstream
failure has its own exit code in evidence.json and leaves rung3.passed false.
A new failure or a different diagnostic fails the comparison.

```sh
./check.sh
env -u RUST_TREE ./check.sh build
./check.sh bench
./check.sh joined
./check.sh replay
./check.sh challenge
./oracle/sweep.sh flow transfer rows admission
```

The build command compiles production K on native and Wasm without
reading the Rust tree. The full command also checks the production Wasm
with its default stack. It reads all 19,000 rows and issues one request
per corpus. The joined command runs this probe on the combined corpus
manifest and writes oracle/portable.json. Both probes read Rust fixtures.
The replay uses a 24,000-word test index and a 1 MiB Wasm test stack.

The separate kmutate sample uses seed 1186, two jobs and four faults per
changed source. The fast command tests the selected cases and reachable
declarations. The fallback runs all fixed cases. A survivor produces a
nonzero exit. Review the TSVs in `$CARGO_TARGET_DIR/captures-mutations`
before replacing affected rows of oracle/mutation-sample.tsv. Record
equivalent changes in mutation-survivors.tsv. After rerunning changed
units, record the result of pins.fingerprints on the joined code and
generated tests under `current` in oracle/mutation-pins.json. The full
check compares the compiler, scripts, vendors, vectors, joined source,
tests and sample before compiling. Replay and challenge are independent
of these hashes so they can be used to measure a fault directly.

The native probe compares all 27 entries with the original. It then
tries skipping K and separately calls K and returns the stock result.
A call counter and an armed stock entry hook detect the two substitutions
at runtime. Each discard probe recompiles the diagnostic with one
entry selected by rustc cfg. The skip probes share a binary.
A separate source check pins the installed Rust code and rejects edits
that skip or discard each forwarded call. Review forwarding.json on
adapter edits.

## Size

The 14 implementation files contain 1,673 K lines. The group has
1,163 lines of Rust adapter code in oracle/adapter.rs, browser.rs, store.rs
and adapter/*.rs, plus 31 injected lines from the lead's geometry adapter
and its import. The remaining 2,962 lines under oracle are test drivers,
probes, overlay setup and K replay helpers. These physical counts exclude
generated bindings, fixtures, vendor copies, the shared group driver and
the linked styles, generator and frames adapters.
