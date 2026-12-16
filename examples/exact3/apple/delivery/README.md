# Apple delivery

Experimental interface. Names in the C column omit exact_delivery_. The coverage table records which parts work. The caller must keep the handle live, borrow a reply only until replacement and release each retained marker separately.

| Rust | K counterpart and owner |
|---|---|
| BootstrapTrust, CrashMarkerSlot, HostConfig, HostSession, SignedUpdateBundle, SignedUpdateMetadata | exact-delivery reexports. The dependency retains the opaque session, trust, leases and marker. |
| AppleDeliveryHost, session, session_mut | ad_step selects the session slot and the reply and error slots. The host lends backing storage. |
| open_json, open_json_with_prior, open_bootstrap_json, open, open_with_prior, open_bootstrap | ad_open validates the arguments and selects launch mode. del_prior classifies the boot id. |
| status, open_asset, report_unhealthy, stage_metadata | ad_step requests the operation and ad_publish records both visible lengths and requests publication or clearing. |
| mark_first_pixel, mark_healthy, mark_abnormal_exit, mark_clean_exit, suspend, resume, abandon, has_boot_attempt | ad_step requests session changes and queries. |
| crash_marker_retain, crash_marker_mark, crash_marker_release | ad_handle gates separate host references. |
| stage_blob_file, activate, activate_with_clock, apply_update, apply_update_with_clock | ad_step validates in order and requests open and staging. ad_clock accepts clock completions. |
| error, close | ad_handle selects borrow or destruction. |

## Reproduction

Run `./check.sh` or `./check.sh bench` with the port environment and RUST_TREE pointing at the pinned checkout. Both include 15 paired timing samples. Use `./check.sh k` without a Rust tree. The check links the same delivery_host.rs twice. One binary uses stock Apple delivery. The other uses a new C adapter over K and the unchanged exact-delivery dependency. The Swift harness runs on macOS. There is no declared downstream Cargo package.

K chooses the launch mode, input diagnostics, decoded hashes, file and session requests, clock acceptance, marker access and output disposition. AdPublication keeps the two independent u64 visible lengths. A failed action preserves the previous reply. A success hides the old error without exposing its storage. Rust holds the ABI loans, physical file, clock and callback, host objects and allocated reply and error buffers. ad_file_error assembles the file-open diagnostic from the path and OS error. The dependency handles JSON, signature checks, durable state and its internal clock scheduling. Output and input loans are bounded by the generated u32 ABI. This experiment leaves shipping Rust in place.

See evidence.json for the remaining harness and vendor counts. Run `kmutate host.lsrk --root . --run './check.sh sample'` for the sampled mutations.

See [the audit response](AUDIT-RESPONSE.md) for the boundary checks, mutation results and mixed binary controls.

## Scaffolding

Adapter total 511 physical lines. `lib.rs` (511).

Harness and tests total 689 physical lines. `check.sh` (6), `check.py` (227), `integration.py` (58), `open.rs` (56), `probe.rs` (210), `publication_tests.lsrk` (12), `tests.lsrk` (106), `wasm.js` (14).

The driver records each test binary’s peak resident set in bytes. This includes the harness, fixtures and linked dependencies. It excludes the separate compiler processes. The mutation samples are separate runs. See `oracle/samples.json` for the compiler and input hashes of each sweep. The full check verifies the sample rows against the source and reruns the faults in `oracle/faults`.
