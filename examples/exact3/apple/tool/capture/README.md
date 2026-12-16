# Apple tool capture

This experiment keeps the Rust tests and shipping implementation. Run
`./check.sh` with the port environment and RUST_TREE set to the Exact3 pin.
`./check.sh bench` runs the paired baseline. The group contributes the
production paths in `order` after controls and selection in the lead join.

## Interface and ownership

| Rust item | K counterpart | Ownership |
| --- | --- | --- |
| CapturedInputs {clock, shown}, for_plan | AtCapturedInputs, at_captured_inputs_for_plan | The job lends validated plan columns and ordered events. Capture publishes no row or one row, retained through the last writer. |
| LinkSelection {native, reports, development, inspect, companion, accessible, navigation, core_in_app, styled, worker}, CapturedInputs::emit | AtLinkSelection, at_captured_inputs_emit | Build lends flags. K chooses and orders symbols, overrides, declarations and aliases. |
| CapturedInputs::emit_worlds, emit_identifiers | at_capture_worlds, at_capture_identifiers | The link job owns both output strings. |
| DialogEntries {commands, guards}, for_plan, emit | AtDialogEntries, at_capture_dialogs, at_capture_dialog_emit | K chooses the optional descriptor, constructor suffix and acknowledgement together. Build retains the prefix. |
| FieldEntries {origin, canvas, selected, companion, submit, completion, commands, autofocus, image_queue_probe, secure, shown}, emit_field_entries | AtFieldEntries, at_capture_fields | Build lends the origin span and selected descriptor. K emits sources, capture and completion code and the optional drain. |
| add_event_sources, add_editor_sources | at_capture_events, at_capture_editors | Selection lends handler facts. K appends each selected path in order. |
| SwiftHooks::select_header_search, no_header_search | at_capture_search, at_capture_no_search | K selects the replacement header_search bit and source suffix. SwiftHooks owns the updated state. |
| emit_installers, check_clock | at_capture_installers, at_capture_clock | K orders installer calls and checks adjacent defines, capture and archive. Build owns flags and any returned diagnostic. |
| sharing::uses_share, uses_open_url, command_refusal | at_capture_command, at_capture_refusal | at_capture_scan resolves bytecode aliases and decodes the command names and arities in K. K combines hits and selects the first refusal and its text. |
| sharing::Commands {field_drain, share, reveal, scheme, open_url}, emit, emit_drain | AtCommands, at_sharing_emit, at_capture_drain | K suppresses duplicate drains and selects source and Swift fragments. |
| clipboard::clipboard_writer (re-export), select | at_capture_select_writer, at_capture_allow | K owns action reachability, alias lookup, grants, arity and standalone selection. The adapter lends typed JSON property names and direct array strings. |
| clipboard::register, link | at_clipboard_register, at_capture_window | K owns declarations, aliases and relative path. The build supplies root and prefix. |
| clipboard::attach | at_capture_request, at_clipboard_attach | K orders generation, file write, optional cache and SDK work, compiler requests and final argument publication. The K schema provider generates Swift. The host owns filesystem and compiler operations. |

Shared records stay in the lead's frozen types.lsrk. The adapter lends byte
windows and consumes only successful results. A short window yields the
negative required length. The build owns and releases destination storage.
The Swift link owner supplies the two fixed session prefix spellings.

## Reproduction

From this directory use the pinned environment with LASER, LASER_LEAN_CHECK,
K_PIN, EXACT3_PIN, RUST_TREE, RUSTUP_TOOLCHAIN, CARGO_TARGET_DIR and
LASER_CACHE_DIR. The default check harvests the original Rust answers in a
private copy, compares them to the committed vectors, runs the four K
executions, checks mutations, builds the lead join and runs both Cargo
configurations. It records failure output even for a matching baseline
failure. The broad comparison excludes the process signal described in
REPORT.md. Ignored simulator cases remain ignored. Rung 3 is open.

* `./check.sh build` builds the static library and ABI with no Exact3
  Rust checkout. `./check.sh replay` also runs the frozen corpus.
* `./check.sh bench` prints paired timings and refreshes baseline.json.
* After a previous linked run, `./check.sh resident` restores the
  original bodies in scratch, runs the isolated resident Canvas test,
  reinstalls the K adapter and runs it again.
* The original capture and Swift sweeps are frozen in oracle/mutations.json
  and oracle/swift-mutations.json. The check verifies their input digests
  and rechecks the capture survivors. Each new sweep checks its own
  source, dependency and test hashes in oracle/requests-mutations.json
  or oracle/url-mutations.json. Its first stage stops at a failed Wasm
  replay.

## What crosses the boundary

The contract compiler, plan storage, decoded manifest, link job,
filesystem and Swift compiler remain with their owners. Capture reads
the validated plan through selection's byte columns and the core-plan
table projection. It resolves aliases before scanning code. K reports
the exact length and chooses both the byte stream and the failure point.
The Rust bridge reserves caller storage, decodes status into the existing
Rust return or panic, appends paths and supplies the requested arguments.
K assigns path separators, argument spans and destinations, formats write
errors and orders the cache flag loan. Rust converts OS strings, calls
fs::write, cache_flags, sdk_directory and run_swift, and returns their
responses. Only static message literals cross into the generated constant
pool. K selects the refusal on every call. The separate Swift library uses the
clipboard package declaration and module-schema generator in K. The
simulator and native report implementations are outside this group.

The ten local production K files have 841 lines. The 99 lines in
vendor/clipboard.lsrk and vendor/site.lsrk are the unchanged core-plan clipboard module and its
record declaration. The lead provides the remaining dependencies in
selection order. The adapter uses the unmodified core-plan Tables encoder
and selection's view encoder. All harness, bridge and generated ABI code
is excluded from port coverage.

The provider snapshot comes from aa4e82d684. The Swift provider has a 21-line entry and a one-line constant schema
loan. `provider/order` lists 25 unchanged module-schema sources. The
build takes only reachable declarations, keeping shared base helpers
private to that archive. `oracle/schema.py` checks the loan against the
unchanged K clipboard package declaration in vendor/package.lsrk. The
Swift body is generated per request. The check compares its length and
contents with Rust before the adapter is accepted.

## Standalone URL test

The release test exercises the linked command scan and emitted sources.
The second test compiles a separate Swift executable. Run the unchanged
harness again with oracle/URLBridge.swift linked to oracle/url.lsrk.
The latter is a test-only K module. The original Swift opener supplies
the differential via the harness UIApplication observer. Foundation
parses the URL and lowercases its scheme. K validates command framing
and Unicode scalars and decides scheme admission. Each of the three
ABI results is independently corrupted and must fail the observer.

## Scaffolding excluded from the count

| Files | Lines |
| --- | ---: |
| Rust reference, generation and benchmark harnesses in oracle | 994 |
| Rust adapter and instrumentation in oracle/adapter, including the 216-line Tables encoder | 763 |
| Selection view encoder copied into scratch from the lead adapter | 43 |
| K test helpers and URL fixture in oracle | 336 |
| Swift test bridge and generated input driver | 107 |
| Python check drivers in oracle | 1039 |
| Python adapter installation and bypass probes | 196 |

Generated bindings and per-case wrappers are build output. The additional
stock test sets up plans through the crate's actual contract compiler.
The independent bypass build calls one original Rust body at a time.
An inner call to K cannot satisfy the outer entry's instrumentation.

The two K examples under repro are separate host boundary checks. Their
invocation is in BLOCKERS.md. They do not count toward test replay.
