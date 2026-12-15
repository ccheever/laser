# Native macOS host in Laser K

Experimental port of exact-macos. [Coverage](coverage.csv) records the actual
implementation. The table below is the target interface, including pending
work. Names use the `mac_` prefix. Re-exports share one implementation.
Fields of each public struct travel together as named projections of its
record, including optional fields and ordered string lists.

| Rust surface | K counterpart | Intended state owner |
| --- | --- | --- |
| DEFAULT_MIN_OS, DEFAULT_WINDOW, WindowConfig, WindowConfig::validate | mac_defaults, MacWindow, mac_window | K holds four f64 dimensions and the retention bit, and selects the first invalid dimension |
| MacosAppConfig, defaults_for, executable_name | MacConfig, mac_defaults, mac_executable | K owns metadata, sanitized slug and executable bytes |
| MacosAppConfig::load, parse_json, validate | mac_load, mac_parse, mac_validate | K owns manifest decoding, defaults, ordered launch and store sources, schemes, flags and errors. Host lends file contents |
| WorkspaceConfig, MacosAppConfig::validate_workspace | MacWorkspace, mac_workspace | K owns pane, divider, document and indicator references, their uniqueness and plan checks |
| admit::MacosAdmissionRefusal, admit_collection, admit_plan, check_macos_plan | MacRefusal, mac_collection, mac_admit, mac_check | K owns refusal order, keys, sites, messages and guidance. Caller holds immutable plan and directory |
| admit::format_refusal_guidance | apple tool guidance | Apple tool owns the shared diagnostic mapping. Root re-exports this, MacosAdmissionRefusal and admit_plan |
| calls::watch_inputs, compile | mac_watch, mac_calls | K owns provider assignment, probes and request order. JS builder supplies bytecode |
| select::SelectedPlan, segmented_controls, select_for_plan | MacSelection, mac_segments, mac_select | K owns feature bits, weights, captured inputs, launch list and archive selection |
| select::macos_target_triple, swift_target_triple | mac_target, mac_swift_target | K selects target bytes from host architecture and minimum OS |
| links::emit_links | mac_links | K chooses and appends header and Swift fragments in order, including optional, desktop, update and module hooks |
| plist::render_info_plist, render_info_plist_with_fonts | mac_plist | K validates config, escapes fields and emits the complete document into a byte loan |
| MacosBuildOptions, MacosProduct, build::HOST_SOURCES | MacBuild, MacProduct, mac_host_sources | Caller supplies options. K owns staging, file inventory, digest, u64 byte totals and publication |
| build::BuildError (Admission, Presentation, Tool), PresentationFailure | MacFailure, MacPresentation | K keeps failure kind, source map, plan and ordered refusals alive through formatting |
| build::compile_app_or_origin, compile_app_plan | mac_compile, mac_plan | K owns source observations, plan bytes and optional envelope. Contract supplies compiler results |
| build_app, build::build_app, build::build_artifacts | mac_build, mac_artifacts | K owns generation lock lifetime, work paths, tool jobs, validation, rollback and release |
| build::app_has_worlds, dev_host_cache_key | mac_worlds, mac_cache_key | K owns manifest query, inventory order and hash state |
| build::build_or_stamp_dev_host_generation, build_dev_generation_observing, build_or_stamp_dev_host | mac_generation, mac_observe, mac_dev_host | K owns generation choice, cache reuse, observed inputs and product transfer |
| build::preview_recipe_args, emit_links, SelectedPlan, macos_target_triple, select_for_plan, swift_target_triple | mac_preview and the links/select entries above | K selects the recipe and ordered arguments |
| package::MacosPackage, ReleaseOptions, package_dmg, package_release | MacPackage, MacRelease, mac_image | K owns image staging, signing, submission, verification, timeout and cleanup. Host performs requested operations |

## Boundary

Inputs are immutable for a call. A u32 offset and length select text in a
borrowed UTF-8 packet. K chooses required space, output order and publication.
A short loan requests growth without publishing partial bytes. For effects,
a driver executes just the pending operation and supplies its completion once.
The session owns the pending request and any acquired handles until release
or explicit transfer. Ordinary refusals carry progress and cleanup status.
On a trap discard unpublished bytes and stop. Charges are unknown and any
completed filesystem publication must be reconciled before retry.

## What runs today

The implementation is experimental and partial. The public table names
the intended surface. Use [coverage.csv](coverage.csv) for delivered
functions and [order](order) for the compilation unit. The five Swift
and header emission files and the plist renderer own their output in K.
The remaining source files have narrower K implementations.

* K emits complete headers and Swift for projected selected plans,
  including update, reader, launch, native view and calls fragments.
  It emits workspace JSON, permission strings, entitlements and plist XML.
* K indexes app.json, validates projected config and window fields,
  matches workspace identifiers, computes executable and bundle names,
  assigns providers, selects launch sources and computes SHA-256 digests.
  K also decides publication and rollback order, tool poll actions, some
  refusal order and feature eligibility, and worker font weights.
* Rust still converts JSON subtrees, builds most typed plans and config
  structures, orchestrates development builds, resolves packages, carries
  diagnostics and implements substantial filesystem and process logic.
  The Rust projection reads plan columns. Core-plan operation 3 selects clipboard reachability, 13 supplies
  literal numeric choices and operation 26 supplies application sources.
  The adapter also supplies Unicode-folded filesystem names. The macOS
  host retains native file descriptors, application frameworks and tools.
* K is built from this directory alone. Base 006, Apple selection,
  plan, core-plan and WebView dependencies are copied without edits.
  The joiner selects only required declarations from providers with
  overlapping dependencies. The Rust source tree is used by the oracle
  and integration drivers. No Rust code supplies K build data.

## Running the checks

Set LASER, LASER_LEAN_CHECK, LASER_PIN, EXACT3_PIN, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE in the pinned toolchain environment. Use
a short scratch root for Cargo because some CLI tests create Unix sockets.
Run Cargo jobs sequentially against a shared target. On Darwin the test
driver uses the installed macOS 26 Command Line Tools SDK if available.

| Command | Result |
| --- | --- |
| `./check.sh build` | Release static library, bindings, IR hash and Lean counts |
| `./check.sh replay` | Committed vectors and protocol tests on native optimized, sanitizer and Pilot builds |
| `./check.sh differential` | Reharvest from locked, offline Rust, compare fixtures, run generated inputs, replay and two deliberate faults |
| `./check.sh host` | Compare launch directories with the stock source walker and streaming digests with hashlib in host-evidence.json |
| `./check.sh bench` | Six alternating process pairs measuring executable names in bench.json |
| `./check.sh integrate` | Both unmodified suites in a disposable Rust copy. Refreshes integration evidence only for matching IR, pins, host and toolchain |
| `./check.sh sweeps` | Resample each local K implementation in scratch. Equivalent survivors also cause nonzero exit |
| `./check.sh` | Native host probes, differential, two reference failure probes and both integrated suites. Writes evidence.json and integration.json and fails if either integrated suite fails |

The normal command reports the recorded mutation sample separately from
the deliberate faults it reruns. [Mutation notes](mutation-survivors.tsv)
explain equivalent survivors. [Case traces](oracle/cases.tsv) count
successful K returns for unambiguous, passing libtest cases. A blank
column gives no runtime evidence. A passing original source assertion
is not a K call. No tests are edited or newly ignored. Each test file
needs every named case observed for even the provisional replay credit.
The 200 dedicated tests include one Linux-only case. Six more cases
live in implementation files. Cargo runs or ignores 205 cases on macOS.

Scaffolding counts are physical source lines. There are 556 Rust adapter
lines plus 216 in the shared table projector, 639 Rust harness lines,
1,009 Python lines including the overlay, 62 shell lines and 300 K protocol
test lines. None are counted as ported. Generated ABI bindings, fixtures
and vendored dependencies are excluded from the implementation count.
This native host targets macOS. The Rust crate has no wasm32 host.
