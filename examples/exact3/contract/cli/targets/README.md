# Contract target admission

This is the targets group of [the compiler](../PLAN.md). The table fixes
the interface before implementation. Check [coverage](coverage.csv) for
what is live. A name here reserves a call site and does not imply parity.

| Rust in module_targets | K | State |
|---|---|---|
| MODULE_TARGETS | CLI_MODULE_TARGETS | Read-only target order |
| reached_module_slices | cli_reached_module_slices | Admission builds a sorted set over pinned plan text |
| module_plan_map | cli_module_plan_map | Admission owns use index and encoded map |
| check_plan_target, check_target | cli_module_targets_check_plan_target | Admission owns seen and reported keys and ordered errors |
| PackageStep, source, view, data | CliPackageStep, cli_package_step_source, cli_package_step_view, cli_package_step_data | Source graph owns specifiers and directory bytes |
| SavedPackage, ProviderIdentity, WebProvider | CliSavedPackage, CliProviderIdentity, CliWebProvider | Admission retains one selection per interface |
| WebProvider::identity, requirements | cli_web_provider_identity, cli_web_provider_requirements | Borrow selection, publish copied identity and requirements |
| package_admission_path | cli_package_admission_path | Caller lends OS bytes and receives the completed suffix path |
| saved_package_admission, saved_entry_admission | cli_targets_admission | Admission owns filtered event and operation sets and sidecar bytes |
| operation_owner | cli_operation_owner | Admission borrows substitute and copies owner |
| portable_path, relative_source_root | cli_targets_portable_path, cli_targets_relative | Admission builds relative components |
| admit_saved_web_plan | cli_admit_saved_web_plan | One attempt owns carried records, matches and failures |
| web_package_bindings, source_web_providers | cli_web_package_bindings, cli_source_web_providers | Admission holds provider rows until binding publication |

| Rust in preflight | K | State |
|---|---|---|
| PreflightDiagnostic, to_json, compile_error | CliPreflightDiagnostic, cli_preflight_diagnostic_to_json, cli_preflight_compile_error | Diagnostic store owns fields, writers borrow them |
| preflight, source_diagnostic | cli_preflight, cli_source_diagnostic | Admission owns attempt and refusal batch |
| ModuleRequirements, read | CliModuleRequirements, cli_targets_metadata | Declaration holds validated module rows |
| ModuleOperation, Operation, InterfaceRequirements, LegacySetting | CliModuleOperation, CliOperation, CliInterfaceRequirements, CliLegacySetting | Requirement store owns child lists |
| PackageRequirements, interface, provider, operations | CliPackageRequirements, cli_targets_interface_rows, cli_targets_provider_rows, cli_requirements_operations | Admission projects interface grants and provider config |
| declaration_issues | cli_declaration_issues | Admission owns shape and operation findings |
| lists_package, selected_targets | cli_lists_package, cli_selected_targets | Borrow manifest and optional target |
| PackageUse, check_packages | CliPackageUse, cli_check_packages | Admission combines source and saved uses with borrowed requirements |
| Issues, new, add, named, unknown | CliIssues, cli_issues_new, cli_issues_add, cli_issues_named, cli_issues_unknown | Admission owns diagnostic cursor and suggestion workspace |
| segment | cli_preflight_segment | Caller lends UTF-8 bytes and destination |

| Rust in sources/preflight | K | State |
|---|---|---|
| Loaded, load_admitted | CliResult, cli_load_admitted | Graph retains file and sources or refusal list |
| preflight_entries, preflight_saved | cli_preflight_entries, cli_preflight_saved | Entry attempt holds manifest, paths, watch and saved uses |
| load_snapshot_entry, load_snapshot_entries | cli_load_snapshot_entry, cli_load_snapshot_entries | Snapshot borrows completed graph and manifest |
| Loader::primary_component_unit | cli_primary_component_unit | Borrow graph in load order |
| Loader::complete, check_local_tags | cli_targets_complete, cli_targets_needs_tags, cli_targets_tags | K selects span indices and formats local name conflicts |
| Loader::packages | cli_targets_package_loans | K chooses borrowed operation and package indices |

Shared records use the numbers in [shared.lsrk](../shared.lsrk).
The graph and declaration leases outlive the synchronous checks. K owns
scratch, retries and publication within the admission pass. A short byte
loan returns -1, invalid text -2 and overflow -3. Consumers discard failed
attempts. Storage belongs to the caller again after the call.

## Implemented boundaries

All three source files are partial. The [group notes](NOTES.md) give the
integration contract, request codes and the missing dependencies.
`cli_check_plan_target` in the crate root belongs to the lib group.

* K constructs the sidecar path, checks relative path syntax, splits
  scoped names, groups reached slices and orders plan lookups. Given the
  replies it checks package identities and target refusals. It owns
  the diagnostic batch through publication. It chooses named, direct
  and carried web providers, including the order of membership checks
  and installation attempts. It matches stable numeric npm ranges.
  It derives Unix relative paths and tests declaration event and call
  membership. Given the compiled calls, events, views and clipboard
  result, it filters the package rows and writes the complete compact
  sidecar with the plan digest. The entry and app writers share this pass.
* K checks a previously decoded manifest and package uses. It decodes
  module and interface rows from borrowed Value trees, including local
  operations, config metadata and all three grant kinds. It selects
  target hosts, checks the roster and config, decodes interface grant
  inheritance, applies module and slice requirements and formats
  findings. It checks declared slice references, formats JSON values
  inside remedies and projects diagnostics to JSON fields and compile
  errors.
* K chooses the entry and capture flag, gates snapshot publication, walks
  component use edges, collects package operation sets and returns the
  ordered distinct diagnostic positions. K now checks loader completeness
  and local tag conflicts and selects the span for each issue. The graph
  stays with the caller.
  `cli_preflight` is the two-phase entry decision within this pipeline.
  It cannot read an application on its own.

Rust retains file and declaration resolution, decoding into typed
requirements, plan and map access, source attribution, watch and loader
state, saved admission decoding, re-encoding in admit_saved_web_plan,
verification and the final binding
objects. Rust `semver` reports invalid syntax and handles versions outside
the numeric subset. Its adapter also serves as the transport for borrowed
trees. The three `PackageStep` constructors have K definitions and no
integrated claim. See [coverage.csv](coverage.csv) for row ownership.

## Checking

Run `./check.sh` here with the compiler and cache environment from
[PORTING.md](../../../PORTING.md), `RUST_TREE` at the Exact3 pin, the
pinned Rust toolchain, Node, Python 3 and `kmutate`. For an archive
without Git metadata set `EXACT3_PIN`. The lane environment supplies
these defaults. Run `./check.sh bench` for the separate path workload.

The check stages its own tree under `CARGO_TARGET_DIR/cli-targets`.
It runs stock Contract and exact-agent-mcp, records original Rust answers
from each assigned test in a separate process, and requires the committed
vectors to match. It then runs `laser test` and a Wasm replay, checks
mutations and installs the K library in a fresh source overlay.
The mutation step verifies the hashes in [mutations.json](oracle/mutations.json).
The command for one fault builds only the joined K replay for Wasm and
exits on the first failure. A changed implementation, test, input vector,
dependency, comparison script or compiler invalidates the affected sweep.
[EXTENSIONS](EXTENSIONS) follows [ORDER](ORDER) in the production join.
Each addition has a separate case file, prefix hash and mutation record.
For example, run `./check.sh focus admission.lsrk` for the reduced
comparison. Use `--sweep` after changing that file or its cases.

The build wrapper compares generated adapter functions and complete
overlays with the reviewed hashes in [entries.json](oracle/entries.json).
For every installed function and K symbol it rejects reverting the body
to the original Rust, both directly and after a discarded K call. This
is a pre-compilation source check. Independent differential runs compare
K outputs with the original Rust functions. The
adapter never rewrites test files. The full command writes
[evidence.json](evidence.json), including both Cargo exit codes and
the names of every failed test. Its comparison requires equal pass,
ignore and failure counts, identical failure names, all 22 assigned
passes and all 19 dependent passes. A matching baseline with failures
does not establish rung 3.

For work on individual stages, `./check.sh reference` checks the
public path oracle and `./check.sh replay` needs no Rust checkout
content beyond pin discovery. `./check.sh harvest` intentionally
regenerates `oracle/calls.tsv` from an existing scratch tree.
`./check.sh install` reuses a built library and stock result.
Run `./check.sh compare` to recheck the trace without updating it.
Stage results stay in scratch. Only a full check writes group evidence.

The scaffolding includes 345 lines of Rust oracle and benchmark code,
587 lines of Rust adapter and probe fragments and 390 lines in the
Python overlay installer. The K replay helpers have 189 lines. These
counts exclude vectors, generated bindings, the lead's compiler wrapper
and implementation code.
