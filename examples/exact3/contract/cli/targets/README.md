# Contract target admission

This is the targets group of [the compiler](../PLAN.md). The table fixes
the interface before implementation. Check [coverage](coverage.csv) for
what is live. A name here reserves a call site and does not imply parity.

| Rust in module_targets | K | State |
|---|---|---|
| MODULE_TARGETS | CLI_MODULE_TARGETS | Read-only target order |
| reached_module_slices | cli_reached_module_slices | Admission builds a sorted set over pinned plan text |
| module_plan_map | cli_module_plan_map | Admission owns use index and encoded map |
| check_plan_target, check_target | cli_module_targets_check_plan_target, cli_check_plan_target | Admission owns seen and reported keys and ordered errors |
| PackageStep, source, view, data | CliPackageStep, cli_package_step_source, cli_package_step_view, cli_package_step_data | Source graph owns specifiers and directory bytes |
| SavedPackage, ProviderIdentity, WebProvider | CliSavedPackage, CliProviderIdentity, CliWebProvider | Admission retains one selection per interface |
| WebProvider::identity, requirements | cli_web_provider_identity, cli_web_provider_requirements | Borrow selection, publish copied identity and requirements |
| package_admission_path | cli_package_admission_path | Caller lends OS bytes and receives the completed suffix path |
| saved_package_admission, saved_entry_admission | cli_saved_package_admission, cli_saved_entry_admission | Admission owns filtered event and operation sets and sidecar bytes |
| operation_owner | cli_operation_owner | Admission borrows substitute and copies owner |
| portable_path, relative_source_root | cli_portable_path, cli_relative_source_root | Admission builds relative components |
| admit_saved_web_plan | cli_admit_saved_web_plan | One attempt owns carried records, matches and failures |
| web_package_bindings, source_web_providers | cli_web_package_bindings, cli_source_web_providers | Admission holds provider rows until binding publication |

| Rust in preflight | K | State |
|---|---|---|
| PreflightDiagnostic, to_json, compile_error | CliPreflightDiagnostic, cli_preflight_diagnostic_to_json, cli_preflight_compile_error | Diagnostic store owns fields, writers borrow them |
| preflight, source_diagnostic | cli_preflight, cli_source_diagnostic | Admission owns attempt and refusal batch |
| ModuleRequirements, read | CliModuleRequirements, cli_module_requirements_read | Declaration holds validated module rows |
| ModuleOperation, Operation, InterfaceRequirements, LegacySetting | CliModuleOperation, CliOperation, CliInterfaceRequirements, CliLegacySetting | Requirement store owns child lists |
| PackageRequirements, interface, provider, operations | CliPackageRequirements, cli_requirements_interface, cli_requirements_provider, cli_requirements_operations | Admission projects interface grants and provider config |
| declaration_issues | cli_declaration_issues | Admission owns shape and operation findings |
| lists_package, selected_targets | cli_lists_package, cli_selected_targets | Borrow manifest and optional target |
| PackageUse, check_packages | CliPackageUse, cli_check_packages | Admission combines source and saved uses with borrowed requirements |
| Issues, new, add, named, unknown | CliIssues, cli_issues_new, cli_issues_add, cli_issues_named, cli_issues_unknown | Admission owns diagnostic cursor and suggestion workspace |
| segment | cli_segment | Caller lends UTF-8 bytes and destination |

| Rust in sources/preflight | K | State |
|---|---|---|
| Loaded, load_admitted | CliResult, cli_load_admitted | Graph retains file and sources or refusal list |
| preflight_entries, preflight_saved | cli_preflight_entries, cli_preflight_saved | Entry attempt holds manifest, paths, watch and saved uses |
| load_snapshot_entry, load_snapshot_entries | cli_load_snapshot_entry, cli_load_snapshot_entries | Snapshot borrows completed graph and manifest |
| Loader::primary_component_unit | cli_primary_component_unit | Borrow graph in load order |

Shared records use the numbers in [shared.lsrk](../shared.lsrk).
The graph and declaration leases outlive the synchronous checks. K owns
scratch, retries and publication within the admission pass. A short byte
loan returns -1, invalid text -2 and overflow -3. Consumers discard failed
attempts. Storage belongs to the caller again after the call.

Run `./check.sh` with the environment in PORTING.md. The first slice
covers raw sidecar path creation. All other logic remains in Rust.
