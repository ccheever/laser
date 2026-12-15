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

## Verification plan

Set RUST_TREE to the pinned Exact3 checkout and source the build environment.
Run `./check.sh` here and `./check.sh bench` for paired elapsed time and
memory samples. The first workload filters the same sequence of app names
with optimized Rust and K, including allocation and publication. Compare
byte counts and contents before timing. Report raw samples in alternating
order without a performance gate. The real dependent is exact-cli.

K owns executable_name. Other entries are planned. The Rust test harness
and benchmark use 103 Rust lines and 243 Python lines. The initial scratch
adapter is 20 Rust lines. None count as ported. Use check.sh build or
check.sh replay to exercise K without reading the reference sources.

The update and native-view emitters are now K-owned. Reader and calls
use K for generation, launch for validation and emission. See the coverage
notes for retained Rust. The adapter replaces functions in a scratch copy,
keeping source-only fixtures on disk. Run ./check.sh integrate for the
mixed-backend test suites. oracle/sweep.sh takes implementation stems.
