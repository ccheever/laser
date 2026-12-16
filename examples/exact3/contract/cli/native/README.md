# Native binding

This is the native group of [Contract CLI](../PLAN.md). This table fixes the
interface before implementation. See coverage.csv for implemented scope.
Numbers in the assigned ledger include the trailing empty segment per PLAN
and LEAD-NOTES (1,523 segments, 1,518 newline-terminated lines).

| Rust item (including reexports) | K interface | Owner and publication |
|---|---|---|
| roster | cli_roster | Native validates manifest tags in order |
| data_words | cli_data_words | Native keeps first-error order and unique words |
| hatch_words | cli_hatch_words | Native retains authored list order or sorted object keys |
| HATCH_PLATFORMS | CLI_HATCH_PLATFORMS | Read-only platform order |
| hatches_on | cli_hatches_on | Native selects and sorts matching words |
| hatch_rows | cli_hatch_rows | Native pairs each sorted word with its mask |
| rust_hatches | cli_rust_hatches | Native chooses platform files and emits HatchKey and includes |
| rust_hatch_entry | cli_rust_hatch_entry | Native chooses host entry and watches |
| write_desktop_hatches | cli_write_desktop_hatches | Native stages install text and decides whether to write |
| android_entry | cli_android_entry | Native orders install and reach requests |
| android_reach | cli_android_reach | Native orders uses and permissions outputs |
| android_permissions | cli_android_permissions | Native combines granted permissions |
| derived | cli_derived | Native owns option scan and unique line/key pairs |
| android_write_permissions | cli_android_write_permissions | Native filters writing bindings and sorts permissions |
| app_text | cli_app_text | Native selects source entries in traversal order |
| check (parent-visible) | cli_native_check | Native orders placed views, fatal and deferred diagnostics |
| packages::Bound | CliBound | Native binding, shared kind 77, extension, root, class |
| packages::bound | cli_bound | Native selects and commits once per extension |
| packages::rust_packages | cli_rust_packages | Native stages modules, entries and watches |
| packages::plan_packages | cli_plan_packages | Native borrows plan and selects desktop target |
| packages::write_desktop_packages | cli_write_desktop_packages | Native decides whether to publish generated source |
| packages::implementation_imports (crate-visible) | cli_implementation_imports | Native chooses refusal or explicit overrides per module |
| slot::NativeSlot | CliNativeSlot | Native binding, kind 78, package, declaration, root, class, native |
| slot::NativeSelection | CliNativeSelection | Native binding, kind 79, optional slot and ordered watched paths |
| slot::native_slot | cli_native_slot | Native owns the single selection, watch order and first failure |

The caller retains manifests, plans and package documents throughout each
synchronous call. Native borrows their row IDs and owns scratch and the
published prefix. Drop unpublished output on refusal or trap. The caller
releases backing loans after consuming the result. Filesystem operations
belong to the host. No loan survives a host call. Preserve OS bytes until
display. Use the shared schema unchanged, then native sources in dependency
order, then replay cases. The package group currently supplies a ledger only.

Run `./check.sh` with the environment in PORTING.md, and `./check.sh bench`
for raw paired measurements. Initial workload is platform mask lookup over
all seven names and near misses. Rotate optimized Rust, a Rust repeat and
K in each round, compare checksums and report paired ratios and memory.
Keep shipping Rust until the integrated workloads establish parity.

Initial oracle scaffolding includes reference.rs and bench.rs. No runtime adapter yet.
