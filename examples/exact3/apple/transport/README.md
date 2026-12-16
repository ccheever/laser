# Apple transport

Experimental interface. Names omit exact_carrier_. Check coverage before use.

| Rust | K counterpart and owner |
|---|---|
| select, archive, carrier_bindings, byte_specimens | at_build controls file operations and arguments, at_span and at_base select argument ranges and roots, at_window selects the path and at_binding, at_piece and at_fragment emit declarations and aliases, at_specimen orders builds. The tool owns Swift execution. |
| lib reexports, exact_links_requests, exact_links_requests_account, transport::select | at_link chooses the registry operation. The session owns the registry. |
| body_ceiling, poll, release, ticket, url, method, request_body, header_count, header_name, header_value | at_poll orders callbacks. The loader lends fields until request release. |
| response, header, body, failure, deliver | at_reply dispatches by tag. AtBody tracks bounded loans through at_window_body and at_write_body. at_transfer orders delivery and kept-image transfer. at_verdict emits verdict bytes. The host holds opaque capabilities and transfers the reply once. |
| open_kept, take_kept, free_bytes | at_kept selects URL and image handling. at_open_error writes the diagnostic around the supplied engine error. The caller frees a transferred image. |
| launch_requests | at_launch filters methods and at_pair builds NUL-delimited headers for the callback. |
| request_debug, debug_free, state | at_probe selects node IDs. at_debug_body writes request bytes as decimal JSON. at_debug and at_state write the outer objects. This file implements calls and contains no test cases. |

Run `./check.sh` or `./check.sh bench` with the pinned port environment and RUST_TREE. Both record timings. Use `./check.sh k` for the portable suite. The archive comparison includes the unmodified build module with test doubles for its parent. The probe runs 144 combinations of calls, headers and selection inputs. See evidence.json for physical adapter and harness line counts, commands and results. The build mutations use `kmutate build.lsrk --root . --run './check.sh sample'`.

## Carrier boundary

The adapter changes a scratch copy of carrier.rs at the policy blocks. K controls clock and polling order, header and body admission, UTF-8 replacement, kept input selection, launch admission, header packing and registry selection. Rust owns the loader and engine, boxed requests, field loans, kept outputs, response storage and debug field codecs. The test path in the manifest is a static library with autotests disabled. The additional native exercise compares the unmodified and mixed carrier on live reply objects. Its 17 output lines are recorded separately from the empty package suite. The unchanged apple/inputs library suite includes this carrier by path. The live fixture passes a reply to a foreign session before delivery and reuse by its owner. Simulator integration remains unverified.

The carrier overlay writes policy changes using Python and a Rust poll loop. See evidence.json for each probe and test. Run `kmutate carrier.lsrk --root . --run './check.sh sample'` and repeat for links.lsrk. A sample has an eight-second bound on Node execution so a non-progressing cursor fails.

See [the audit response](AUDIT-RESPONSE.md) for the boundary checks, mutation results and mixed binary controls.

## Scaffolding

Adapter total 329 physical lines. `build.rs` (172), `deliver.rs` (18), `overlay.py` (120), `poll.rs` (19).

Harness and tests total 1206 physical lines. `check.sh` (6), `body_tests.lsrk` (26), `carrier_probe.rs` (40), `check.py` (269), `debug.rs` (19), `debug_body_tests.lsrk` (11), `exercise.rs` (40), `integration.py` (58), `live.rs` (114), `probe.rs` (188), `tests.lsrk` (421), `wasm.js` (14).

The driver records each test binary’s peak resident set in bytes. This includes the harness, fixtures and linked dependencies. It excludes the separate compiler processes. The mutation samples are separate runs. See `oracle/samples.json` for the compiler and input hashes of each sweep. The full check verifies the sample rows against the source and reruns the faults in `oracle/faults`.
