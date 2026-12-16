# Unfinished command rows

From the command directory, with the lane environment loaded, run
`python3 repro/run.py`. It stages seven tests under CARGO_TARGET_DIR
and verifies each entry in the compiler's JSON report. The ahead test
uses the driver's compile entries joined with the shared call protocol.
The warning fixture hashes both source revisions with the edits module.

These are positive tests of the last available operation. They do not
supply the missing producer's answer. No compiler failure is implied.

| Reproduction | First missing operation |
|---|---|
| main | The editor job needs cli_editor_symbols_json from symbols. |
| build | Request 32 needs compile_path_for_build from driver. |
| build_ts | A valid Err object and incomplete JSON both leave the success decoder. Rust supplies the public error details. |
| ahead | Load and overlay require compile responses for stages 10 and 11. |
| build_refusals | No native TypeScript pack is configured. The Rust fixture checks EXACT_TS_TOOLS_DIR before invoking any command. |
| build_warnings | The edits provider needs to produce the unknown-tag diagnostic and retain the fixes for the original revision. |
| it_main | No standalone test exists in the registration root. Even one registered build needs the driver. |
