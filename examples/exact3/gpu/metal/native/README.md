# Native Metal operations

This group owns the portable choices around Metal effects. The exported
crate API is mapped in [the lead table](../README.md). These are internal
interfaces. Consult [coverage.csv](coverage.csv) before using an operation.

| Rust boundary | K operation | Ownership |
|---|---|---|
| EncoderScope::open, Encoding::end and Drop, FailedEncoding::close and Drop | gm_scope_open, gm_scope_event, gm_encoding_open, gm_encoding_close | K records a close before the native call, orders retries, retains a failed pair through recovery and decides final quarantine. Host holds both Objective-C objects. |
| native, error_text, command_buffer_error, consumed_payload_refusal, os_build, host_time_ns | gm_native_message, gm_native_background, gm_native_step, gm_native_os_build, gm_report_ns | K owns exception diagnostics, domain and code classification, bounded error traversal, build identifier length and clock conversion. SDK owns raw exceptions, error objects and clock. |
| Layer, Claim, swap_claim | gm_layer_open, gm_layer_raw, gm_layer_drop, gm_native_claim | Host enters the layer monitor and reads association identity. K authorizes replacement. The host releases on the designated thread. |
| texture, write, read, draw, sizes, pass_color, pipeline_color | gm_native_texture, gm_native_span, gm_native_rows, gm_native_draw, gm_native_inline, gm_native_color | K selects shape, usage, count, offset and valid buffer ranges. Host binds descriptors, lends bytes and issues encoder calls. |
| read_bytes, private_buffer, load_clamp_pipeline, compute_sizes, compute_set_bytes | gm_native_span, gm_native_scratch, gm_native_clamp, gm_native_inline | K checks bounds and decides allocation and pipeline order. SDK owns the library, buffer, function and actual dispatch. |
| on_presented, record_presented, presenting_completion, on_completed, session_state | gm_native_handler, gm_native_presented, gm_native_session | K chooses delivery mode and eligibility to publish the first picture and classifies session observations. Host registers and retains blocks and owns the atomic flag. |
| build.rs | gm_native_sdk | K chooses the Apple SDK, deployment flags and shader language standard. Cargo runs the host compilers. |
| attach_compute_timestamps | gm_compute_stamp | K orders the five SDK messages and supplies the slot, buffer token and two checked sample indices. |
| host_tests, ffi_faults, public_api, no_translator | Rust tests and doubles | These stay in the original workspace. Test-only scanning, compilation, SDK queries and fixture baking remain Rust. |

The host supplies each synchronous observation once. Only a completed
operation can publish an object or bytes. The encoder's exceptional
drop path consumes its last state even when a foreign exception skips
the ordinary return. The group does not redefine shared records.

## Running this group

Run `./check.sh` here in the same environment as the parent driver.
It builds each K implementation with Lean, compiles the reference
functions with scripted native objects, compares all saved observations
and exercises selected faults. `./check.sh build` and `./check.sh replay`
work without Rust sources. For a targeted replay set GM_NATIVE_FOCUS to
limits, encoding, errors, present, host, draw, sdk or stamp. Only `harvest` and
`record` refresh the committed TSVs. The default check only compares them.

The group [evidence](evidence.json) records differential checks.
[Parent evidence](../evidence.json) supplies the integration results.
The parent stages a single release library, runs Metal and painter and
temporarily bypasses selected native paths. The three tests in ffi_faults.rs
exercise pipeline exception delivery, two failed closes and first
picture publication. Each of the three must pass normally and fail when
its K path is skipped. The host layer doubles and source,
header and dependency audits are platform work with no K claim.

## SDK and compute probes

Cargo links the scratch build script to the joined library on the Apple
host. The differential extracts the two original target matches and the
simulator and Catalyst predicates. It compares all four selected fields
on 1,250 combinations, including unsupported names and suffixes. A separate
recording descriptor observes the original compute timestamp attachment
messages. On wasm32 every shorter loan must fail before a write.

The isolated check compiles K with deliberately changed results for the
two new adapters, five buffer operations and three draw operations.
Each stock-result control executes the challenged adapter and then uses
the original Rust operation on a fresh object. Other native paths still
have narrower controls. The Apple check reads the real compute attachment
and tests that skipping it leaves the buffer missing.

Scaffolding totals 1391 Rust oracle lines, 508 Rust adapter lines, 665 Python lines, 157 K replay lines, 18 shell lines and 34 Node lines.
