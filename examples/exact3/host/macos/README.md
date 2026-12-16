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
| WorkspaceConfig, MacosAppConfig::validate_workspace | MacWorkspace, mac_workspace, mac_workspace_plan, mac_workspace_error | K owns pane, divider, document and indicator references, their uniqueness and plan checks |
| admit::MacosAdmissionRefusal, admit_collection, admit_plan, check_macos_plan | MacRefusal, mac_collection, mac_admit, mac_check | K owns refusal order, keys, sites, messages and guidance. Caller holds immutable plan and directory |
| admit::format_refusal_guidance | apple tool guidance | Apple tool owns the shared diagnostic mapping. Root re-exports this, MacosAdmissionRefusal and admit_plan |
| calls::watch_inputs, compile | mac_watch, mac_calls | K owns provider assignment, probes and request order. JS builder supplies bytecode |
| select::SelectedPlan, segmented_controls, select_for_plan | MacSelection, mac_segments, mac_node_features, mac_has_prop, mac_select | K owns feature bits, weights, captured inputs, launch list and archive selection |
| select::macos_target_triple, swift_target_triple | mac_target, mac_swift_target | K selects target bytes from host architecture and minimum OS |
| links::emit_links | mac_links | K chooses and appends header and Swift fragments in order, including optional, desktop, update and module hooks |
| plist::render_info_plist, render_info_plist_with_fonts | mac_plist | K validates config, escapes fields and emits the complete document into a byte loan |
| MacosBuildOptions, MacosProduct, build::HOST_SOURCES | MacosBuildOptions, MacosBuildRequest, MacProduct, mac_host_sources | Caller supplies options. K owns staging, file inventory, digest, u64 byte totals and publication |
| build::BuildError (Admission, Presentation, Tool), PresentationFailure | BuildError, PresentationFailure, MacosBuildCompletion | K keeps failure kind, source map, plan and ordered refusals alive through formatting |
| build::compile_app_or_origin, compile_app_plan | mac_compile, mac_plan | K owns source observations, plan bytes and optional envelope. Contract supplies compiler results |
| build_app, build::build_app, build::build_artifacts | mac_build, mac_artifacts | K owns generation lock lifetime, work paths, tool jobs, validation, rollback and release |
| build::app_has_worlds, dev_host_cache_key | mac_worlds, mac_cache_key | K owns manifest query, inventory order and hash state |
| build::build_or_stamp_dev_host_generation, build_dev_generation_observing, build_or_stamp_dev_host | mac_generation, mac_observe, mac_dev_host | K owns generation choice, cache reuse, observed inputs and product transfer |
| build::preview_recipe_args, emit_links, SelectedPlan, macos_target_triple, select_for_plan, swift_target_triple | mac_preview and the links/select entries above | K selects the recipe and ordered arguments |
| package::MacosPackage, ReleaseOptions, package_dmg, package_release | MacPackage, ReleaseOptions, mac_image | K owns image staging, signing, submission, verification, timeout and cleanup. Host performs requested operations |

## Shared macOS release types

The [export list](EXPORTS.md) describes the stable request, both option
records and the success, admission, presentation and tool completions.
Vendor [one K module](shared/release.lsrk). It has no imports. Its
[separate consumer](oracle/release_client.lsrk) exercises the interface
without including the rest of the host. The adapter uses the records in
the build preflight. It lends native paths and string slots and projects
the returned failure into a Rust BuildError. Compilation and packaging
effects still run in the existing providers.

## Boundary

Inputs are immutable for a call. A u32 offset and length select text in a
borrowed UTF-8 packet. K chooses required space, output order and publication.
A short loan requests growth without publishing partial bytes. For effects,
a driver executes just the pending operation and supplies its completion once.
The session owns the pending request and any acquired handles until release
or explicit transfer. Ordinary refusals carry progress and cleanup status.
On a trap discard unpublished bytes and stop. Charges are unknown and any
completed filesystem publication must be reconciled before retry.

For launch, a packed list above 1 MiB switches to windowed validation
and emission. A single name may span multiple loans. K compares equal
prefixes across windows, rejects duplicates and selects the next handle.
Directory sessions process bounded batches in manifest order. The host
retains borrowed names, paths and storage between K requests.

## What runs today

Nine of eighteen implementation rows are complete at rung 2. The
[ledger](coverage.csv) identifies the nine partial rows and their retained
Rust responsibilities. The table above describes the intended port.
[order](order) lists the code that actually builds.

* K generates headers and Swift for projected plans, workspace JSON,
  permissions, entitlements and plist XML. It drives launch discovery,
  web document reads and writes, directory copying, publication checks,
  replacement and rollback. Rust supplies path, file and directory handles
  and performs the requested operations.
* K indexes app.json, reads typed fields and string lists, checks workspace
  roles, chooses providers and controls admission order. It computes the
  Swift cache hash and pack recipe bytes. A K controller drives pack
  export and import. The Record decoder checks sequences, maps, duplicate
  fields and digest equality. Rust still builds the archive recipe and
  formats malformed Record diagnostics with serde.
  K traverses plan rows to select menu, window, segment, editor and
  form-control features. K also selects worker features and sequences
  disk image and ticket commands.
* Rust provides serde traits and error details, Unicode normalization,
  resource descriptors, Contract, TypeScript and archive build services,
  substantial feature and plan projections, staging and tool invocation.
  Core-plan bytecode queries 3, 13 and 26 select clipboard reachability,
  numeric choices and application sources. The native tables provider
  supplies AppKit window and shortcut predicates.
* K uses local files plus byte-verified copies under vendor, including
  base 007. Rust sources supply the oracle and the integration copy.

### Changes under compiler 3214567e

| Source | Decisions and data moved to K | Remaining boundary |
| --- | --- | --- |
| build.rs | Work directory requests, UTF-8 and I/O errors, cache header order | Contract compiler callback, generation and staging |
| select.rs | Archive piece, catalogue and all no_std conditions | Apple captured-input and other capability queries |
| resources.rs | Original and ICU-folded ancestor traversal, including unequal byte lengths | ICU, Mapping serde and descriptor operations |
| lib.rs | Shared window and app defaults, version and identifier fields | Public serde traits and diagnostics, file reads |
| package.rs | Submission and child-process errors, Unicode stderr trimming, timeout text | Submission visitor, signing, staging and Command |
| calls.rs | Filtered source payload in manifest order and provider errors | Contract declarations, TypeScript resolution and Ibex |
| admit.rs | Refusal order, motion tags, messages and guidance | Guarded styles, site projection and linking |
| prebuilt.rs | Recipe, store and digest request order, successful field assembly without a Rust Record | Archive recipe and serde rejection diagnostics |
| workspace.rs | Duplicate precedence, missing-node and role selection and diagnostic text | WorkspaceConfig visitor, debug formatting and node projection |

The [pre-change run](oracle/update7-baseline.json) records the compiler
comparison and paired navigation repetitions. The remaining source rows
retain their partial status. No platform tests were changed or unignored.

## Running the checks

Set LASER, LASER_LEAN_CHECK, LASER_PIN, EXACT3_PIN, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE in the pinned toolchain environment. Use
a short scratch root for Cargo because some CLI tests create Unix sockets.
Run Cargo jobs sequentially against a shared target. On Darwin the test
driver uses the installed macOS 26 Command Line Tools SDK if available.

| Command | Result |
| --- | --- |
| `./check.sh shared` | Compile a separate release client, run its three-arm tests and optimized wasm32 export and verify both targets with Lean |
| `./check.sh build` | Release static library, bindings, IR hash and Lean counts |
| `./check.sh replay` | Committed vectors and protocol tests on native optimized, sanitizer and Pilot builds |
| `./check.sh differential` | Reharvest from locked, offline Rust, compare fixtures, run generated inputs, replay and seven deliberate faults |
| `./check.sh wasm` | Execute the exported K cases in Node on wasm32 |
| `./check.sh generated` | Run seeded million-input loops and exhaustive short launch lists against pinned Rust |
| `./check.sh native` | Compare emitters, web, publication, host packs and worker plans |
| `./check.sh host` | Compare launch directories with the stock source walker and streaming digests with hashlib in host-evidence.json |
| `./check.sh probe` | Compare the supplemental Rust answers and require each listed individual bypass to break an assertion |
| `./check.sh bench` | Six alternating process pairs measuring executable names in bench.json |
| `./check.sh integrate` | Source-order controls, both full suites on stock and in a disposable Rust copy. Refreshes integration evidence only for matching IR, pins, host and toolchain |
| `./check.sh sweeps` | Resample each local K implementation in scratch. Equivalent survivors also cause nonzero exit |
| `./check.sh` | Native host probes, differential, stock and integrated suites. Writes evidence.json and integration.json. Requires matching named failure sets and totals |

[Per-file sweep records](oracle/mutation-runs.json) identify the original
compiler and fingerprint the implementation, its selected K tests, fixtures,
production vendors and results. The Contract and JS mirrors are used only by repro.
The normal command reports the recorded mutation sample separately from
the deliberate faults it reruns. [Mutation notes](mutation-survivors.tsv)
explain equivalent survivors. [Case traces](oracle/cases.tsv) count
successful K returns for unambiguous, passing libtest cases. A blank
column gives no runtime evidence. A passing original source assertion
is not a K call. No tests are edited or newly ignored. Each test file
needs every named case observed for even the provisional replay credit.
The 200 dedicated tests include one Linux-only case. Six more cases
live in implementation files. Cargo runs or ignores 205 cases on macOS.

The fault check skips each observed ABI entry in a separate process and
reruns a passing libtest case. A second run executes K, records its
completion, clears its edited buffers and substitutes the default return.
An adapter that ignores K must fail this control. If the original tests still pass, an
independent comparison against stock Rust must fail on that bypass.
A missing completion alone fails the gate. The additional comparisons
never contribute to the original test counts or case coverage.
See [the audit response](AUDIT-RESPONSE.md) for the measured scope.

Two link plans replay in full bytes. All 257 plans also replay both
outputs by length and FNV-1a digest on each K arm and wasm32. The
native harvest checks the bytes before accepting the recorded digest.
The host check substitutes a Rust sort in the helper and again in the
source walker itself. The source walker also has to follow a reversed K
comparison. Re-sorting its output in Rust fails this challenge. Both host
and integrate exit 2 on a bypass before running Cargo. The full comparison
preserves stock failures separately and keeps rung3_passed false on any
integrated failure, even if the two suites agree.
The launch probe times 1,000, 10,000 and 50,000 names and paths against
Rust, including duplicate rejection and exact PathBuf order.
Run `python3 -B oracle/ledger.py` to verify the source inventory, coverage,
observed completions, pins, sweep rows and survivor notes. After collecting
new separate samples, `--refresh-sweeps` updates only that evidence field.

The nine small examples under [repro](repro) exercise remaining provider
boundaries. After sourcing oracle/sdk.sh, run `python3 -B repro/check.py`.
The examples are separate from the port result.

There are 4,401 local implementation lines in 30 K files. Scaffolding
has 1,363 Rust adapter lines, 216 lines in the shared table projector,
1,465 Rust harness lines, 1,857 Python lines including repro/check.py,
88 shell lines, 17 JavaScript lines, 1,094 K protocol test lines, 74 K
client lines, 84 K
mutation regression lines and 87 K reproducer lines. These counts exclude
generated ABI files and fixtures. WebAssembly tests the K implementation.
Native integration was measured on macOS arm64.
