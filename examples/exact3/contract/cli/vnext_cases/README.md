# Contract vNext fixture replay

The six assigned files contain integration tests and no library exports.
The test crate in tests/vnext/main.rs has the following crate-visible
surface. Test bodies and their assertions stay in Rust. The fixture
prefix is `test_cli_vnext_cases_`.

| Rust item or private test group | K interface or required provider | State and lifetime |
|---|---|---|
| exact_runner module | external runner fixture from tests/support/core_runner.rs | The Rust runner owns the kernel, event queue and requests until each boot is dropped. |
| EmptySource and DataSource::query | cli_vnext_unavailable | Stateless. The caller lends a source name and owns the returned error bytes. |
| boot and llp1223_001::boot_plan | cli_compile, plan codec and runner boot | Driver publishes one plan or the first error. The runner takes the decoded copy. |
| view_id | cli_vnext_view_id | First matching live node in kernel order. The caller retains the tree through the lookup. |
| text_of | cli_vnext_text | K selects direct text or joins one level of children in order. The caller lends property bytes and gets a synchronous output prefix. |
| llp1259, llp1223_001, llp1223_002 and main compile cases | cli_compile, cli_compile_path and cli_vnext_scan | Each case owns its source snapshot, raw token loan and stack. K validates and scans the source. The driver owns subsequent passes. |
| llp1261::warnings_of and shorthand cases | cli_compile_warned and cli_compile | The driver owns warnings, the fixture observes ordered IDs and messages. |
| llp1223_003 holes, check and fix cases | cli_compile_path_source_all, cli_check_path, cli_check_path_source and cli_check_and_fix_path | The edit owner holds file revisions, suggestions and committed replacements. Each case releases its temporary files. |
| llp1223_003 and main preview and why cases | cli_verify_previews_path_json, cli_previews_json, cli_why_json and cli_why_path_json | The producer retains the graph through projection. Each call returns a fresh report. |
| main CST cases | cli_vnext_scan and syntax CST producer | The fixture owns source bytes through the last raw span. Syntax owns grammar events and tree assembly. |

The driver and edits directories initially contain assignment ledgers only.
A planned entry in this table does not establish coverage. See coverage.csv
for the evidence level and NOTES.md for outstanding joins.

Run `./check.sh` with the port environment and RUST_TREE set to the
pinned reference. Run `./check.sh bench` for alternating paired native
samples. The workload is fixture text projection on the same ordered
property values, with output checked outside the timed loop. Record raw
elapsed times and memory separately. This does not measure compilation.
