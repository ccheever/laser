# Apple command diagnostics

This group owns the failure, library entry points and command dispatch
in the six paths in coverage.csv. The table maps the interface, including planned child owners.
K owns the three source rows, including raw simulator input and typed errors.
The pinned Swift ratchet prevents a rung 3 claim.

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| failure, Failure, Result, Usage, Environment, Findings, Admission, Internal, Compile | at_failure_class, at_diagnostics_payload, at_failure_packet, at_failure_list | K checks the tag and payload spans. The Rust enum projects the public type |
| CHECK_FAILED, ENVIRONMENT | at_check_failed, at_failure_outcome_of | K emits both IDs, catalogue titles and diagnostic fields. Public Rust constants are retained for callers |
| Failure::usage, environment, From of String and &str | at_failure_new | K validates and copies into an exclusive loan. Rust retains the typed variant |
| Failure::finding, check_failed, compilation_refusals | at_check_failed, at_compilation_refusals, at_failure_packet | K builds command fixes in input order |
| Failure::class, outcome, outcome_of | at_failure_class, at_failure_outcome_of | K selects class and writes the refusal with the selected argv |
| Display, From of Failure for String | at_failure_display, at_failure_list, at_compile_format | K formats locations, separators and both compiler error forms from raw fields |
| root, tool_command, raise_open_file_limit | at_root, at_limit, at_command_step, at_effect_step | K appends the relative path and requests limit operations. Host canonicalizes and performs OS calls |
| strings, run, sdk_tool, terminate | at_strings, at_run, at_sdk_tool, at_terminate | Host lends captures and status. K owns limit and spawn transitions, trimming, classification and refusal text |
| swift_module_cache, run_swift | at_swift_module_cache, at_run_swift | Job owns override or derived path and extended command |
| artifact | at_digest_step, at_artifact | K hashes the file in 2^28-byte pieces, then emits the relative path, byte count and SHA-256 revision after a read completion |
| envelope, envelope_of | at_envelope_of | Command owns the receipt, outcome and ordered fixes until transfer |
| build_request, test_request, build_request_from, target | at_build_request, at_test_request | K checks host and target before borrowing child build or test job |
| qualify, SUITE, qualification_outcome | at_qualification_step, at_qualification_decode, at_qualify, at_suite, at_qualification_outcome | K orders cleanup, child, evidence and artifact requests, then publishes findings |
| AppTarget, parse_app_target, USAGE, operation, main | at_cli_args, at_parse_app_target, at_operation, at_main, at_cli_read, at_effect_step | Command chooses the first error or child, captures its result and orders output and exit |
| admit, admit_ios_plan, IosAdmissionRefusal | at_admit_ios_plan, AtIosAdmissionRefusal | Admission group |
| build, interactive, launch, ledger, ratchets, selection, simulator | at_build, at_select_simulator, at_schedule, at_ledger_of_link_map, at_ratchets_check, at_selection_required_inputs, at_simulator_start | Respective product, device, measurement, symbol and selection groups |
| calls_wire, order_file, recorded_canvas | external wire source, at_validated_order_file_parse_bytes, at_recorded_canvas_commands | External package, ordering and canvas groups |

## Calling the port

Join the files listed in `order` in that order. The local driver
normalizes indentation in scratch and leaves the vendor files intact.
The group uses the scalar representations in the lead plan directly.
No shared declarations are duplicated. The data sources are base 007
text, digest, JSON, pull, fields, number and radix (byte for byte the files of snapshot 007; the directory name vendor/base/006 is older), and cli/op JSON, diagnostics, records,
request and envelope. The Unicode table is checked in as K data.

`at_diagnostics` accepts a mode and a typed JSON tuple. See
`oracle/reference.rs` and `oracle/continuations.py` for exact tuples.
Allocate one scratch byte per input byte, four u32 tape cells per
input byte plus four, and input length plus four u32 entries for
deduplication. The caller supplies an exclusive output window. A
positive length publishes only that prefix. Zero rejects a tuple.
Discard the scratch output on 0xffffffff and grow the window for a
well-typed call. The adapter retries only pure writers. Inputs come
from typed projections, so this interface assumes the documented shape.

| Modes | Operation |
| --- | --- |
| 0–7, 10–15 | Failure outcomes, findings, compile refusals and display |
| 20–22 | Suite command, qualification outcome and envelope |
| 30–35 | Option scan, app target, receipt argv, terminal lines, product completion and tagged app parse |
| 40–45 | Child result, SDK result, termination result (segment replies) and argv, string list and Swift argv |
| 50–52 | Build, test and simulator evidence decisions |
| 60–68 | Workspace paths, revision command and host error text |

Three continuations use the same frame. `at_command_step`,
`at_qualification_step` and `at_effect_step` take 17 u64 cells in
AtJob then AtRequest order. Start with a fresh zeroed job and a caller
generation. Pass no completion initially. Return exactly eight
AtCompletion cells on resumption. K matches generation, sequence,
operation and handle before advancing. Status 1 means short state, 2
means already published, 3 means a mismatched or unsolicited completion
and 4 means cancellation. The caller releases all borrowed captures
and windows after publication or abandonment. No job owns a persistent
OS handle. Child owners still construct products, run device commands
and provide their results. Rust retains OS resources, public type
storage and output streams. No credit here covers the child jobs.

Artifact display follows Unix Path component matching. For example,
removing the root `/a/b` from `/a/./b//c//d/.` leaves `c//d`. A failed
match preserves the original bytes, then display replaces invalid
UTF-8. The caller lends a display buffer, 71 bytes for the revision
and one u64 for the size. Discard both byte windows on 0xffffffff.
Only a successful call publishes the size.

The simulator accepts raw bytes through `at_qualification_decode`.
It runs the base 006 JSON reader, orders keys and collapses duplicate
names before visiting the findings. Schema checks include positional
records, optional fields, nested consequences, edit and command actions,
unit variants, integer limits and the first error in traversal order.
A positive length publishes the canonical document. A negative length
publishes that many error bytes in magnitude. Zero requests more
storage. The adapter doubles the windows and retries this pure step.
Only accepted documents enter the typed mode 52 path.

The ABI for `at_diagnostics_encode` takes a UTF-8 loan and pairs of
u64 cells. Tags 0 through 5 carry null, Boolean, unsigned and signed
integers, float bits and exclusive string ends. Arrays and maps (6 and
7) carry child counts including map keys. Records (8 through 18) use
declaration order. Class, severity, applicability and action occupy
19 through 22. The caller lends three u32 cells per open container.
K writes JSON keys and values. Zero refuses malformed framing and
0xffffffff requests output growth. `at_diagnostics_unpack` takes a
completed writer result and publishes the scalar fields and byte spans
needed to reconstruct Rust values. The Rust projections borrow fields
and construct public types without calling a serde codec.

The typed failure adapter lends the compiler's raw pass, id and
message bytes followed by each path and note. The first three u32
ends delimit the strings. Six cells per location give line, column,
end column, source id, optional file end and note end. A missing path
uses 0xffffffff. In a diagnostic list, four u64 cells per entry give
optional file end, line, column and message end. A published packet
gives six end offsets and two tags. The field order is in payload.lsrk.
All spans refer to caller loans. The published data belongs to the
caller. The K implementation of failure.rs uses no Rust serde adapter.

The command boundary takes one byte slice and one u32 end per argument.
K owns quoting and validates each UTF-8 argument separately. The terminal
reader returns an exit code and ordered string spans. The command uses
the serialized K envelope directly. Operation 28 requests the selected
child, 29 writes to handle 1 or 2 and 30 requests process exit. The
terminal job spends one remaining line on each stderr completion.
The shim maps child names to their public APIs and performs each primitive.
The original plain-label test runs again with the lead's selection
and stamp providers. Its six plans also have separate Rust reference
vectors for requests, catalogue bits, theme words, presentation flags,
stamp answers and refusal rows. The
joined check uses the shared types and provider files in the parent
Apple tool checkout without changing them.

Child output never enters a loan. Modes 40 to 42 take
`[program, argv, status, launch error or null, success]` and reply
`[rank, segments]`: a segment is literal text or a stream number (1
stdout, 2 stderr, 3 stdout without surrounding whitespace). The host
reads each stream in windows of at most 2^28 bytes; `at_lossy_cut`
chooses where each piece ends so that no UTF-8 sequence or maximal
invalid prefix crosses a cut, `at_lossy` decodes the piece,
`at_trim_count` counts whitespace bytes at either end of a piece, and
the host copies the segments in K's order. Rank 5 is terminate's
refusal: the host feeds the message through `at_gone_step` and
`at_gone` gives rank 0 (the process had exited) or 4. Mode 65 replies
with segments in the same way for the child's stderr.

## Limits

These are the inputs where Rust answers and K does not. Each is a
result, not a trap: K writes a refusal value. Because of them the
`lib.rs` and `failure.rs` rows are `partial`.

| Input | Limit | K answer |
| --- | --- | --- |
| qualification envelope read by `qualify` | at most 1,073,741,822 bytes. The decoder's tape takes four u32 cells per byte plus four. | `Failure::Internal("qualification envelope exceeds the 1073741822-byte decode limit")` from `at_decode_credit`. It is checked before each decode attempt, after `at_decode_grow` has doubled the scratch up to the limit, and before the typed mode 52 call. |
| a diagnostic message (`Failure::outcome_of`, `check_failed`) | at most 1,073,741,822 bytes. The envelope's tuple reader has the same tape. | The message is replaced by K's `text exceeds the 1073741822-byte limit of the diagnostics envelope` (`at_text_credit`). |
| the envelope tuple (`envelope`, `envelope_of`) | at most 1,073,741,822 bytes of text and tuple | An `Internal` envelope with the same refusal |

These inputs answer as Rust does at any size:

- **Child stdout and stderr:** K reads them in pieces. The check compares
  2^28−16, 2^28+1 and 1,500,000,000 bytes with `String::from_utf8_lossy`
  and `str::trim`.
- **Artifact files:** hashed in pieces (`at_digest_step`, then
  `at_artifact`). The check hashes sparse files of 2^28−1, 2^28, 2^28+1,
  2^32−1, 2^32 and 2^32+1 bytes against sha2.
- **A `Failure` message's construction and `Display`:** K validates it
  in pieces cut by `at_lossy_cut`.

Lifting the remaining three limits needs a streaming JSON reader and an
envelope writer whose text fields stay in Rust storage, as child output
does.

## Reproduction

Set `LASER`, `LASER_LEAN_CHECK`, `K_PIN`, `EXACT3_PIN`, `RUST_TREE` (the
Exact3 tree at `EXACT3_PIN`), `CARGO_TARGET_DIR` and `LASER_CACHE_DIR`,
then run `./check.sh` from any checkout; it names no lane or absolute
path. The default uses a disposable
workspace below `CARGO_TARGET_DIR/diagnostics`. The tests use the pinned
Rust toolchain, offline locked Cargo, the configured Laser and Lean
checker, Node, Python 3 and kmutate. On macOS the native K arms use the
26 SDK with clang's default configuration off, and where the ASan
runtime of the clang on `PATH` hangs at start (Homebrew LLVM 21 on
macOS 27) only the sanitizer arm compiles with `/usr/bin/clang`;
evidence.json records this under `host_workaround`.

* `./check.sh build` verifies the production library with no Rust tree.
* `./check.sh replay` also regenerates the reference vectors, rejects
  drift and runs the diagnostics three-arm tests. The default command
  adds the joined label replay and its negative control.
* `./check.sh integration` runs the other groups' Cargo integration
  targets in scratch and writes integration.json. Use a separate
  CARGO_TARGET_DIR if running it concurrently with the main check.
* `./check.sh baseline` restores the pin, reruns the failing integration
  targets from integration.json and records baseline.json. Both extra
  commands propagate a failing test after writing their results.
* `./check.sh generated` runs the optimized generated comparisons.
* `./check.sh bench` prints paired nanoseconds, checksums and peak RSS.
* `./check.sh` runs the correctness checks, including Wasm, mutation,
  the pinned control, adapter probes, assigned tests and wider suites.
  It records the results in evidence.json. It exits zero when every
  stage holds and every failing integration test also fails, with the
  same refusal, on the unmodified Rust control (the pinned Swift
  ratchet currently fails on both); otherwise it exits nonzero.
  A successful mutation sample is reused only for identical joined
  source, assertions, compiler pin, order and mutation driver.

The original test sources remain byte-identical. In integration the
termination shim checks K's requested TERM arguments and substitutes
signal zero for the kernel permission and existence probes. This keeps
the tests from signaling unrelated processes. The separate continuation
tests exercise the original TERM text. No successful live TERM is claimed.

The 1,688 production K lines include one generated data line and exclude
vendor code. The oracle outside the adapter has 2,736 lines (1,533 Rust,
751 Python, 439 K test and 13 JavaScript). The adapter and probes
add 1,558 lines (1,349 Rust and 209 Python). The shell driver has 23 lines.
Counts exclude JSONL data, timings and generated bindings.
