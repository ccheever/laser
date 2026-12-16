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

## Running the comparison

Source the lane environment and run `./check.sh` from this directory.
For a standalone checkout, set RUST_TREE to the pinned Exact3 tree,
EXACT3_PIN and K_PIN to its revision and the Laser build revision, LASER
and LASER_LEAN_CHECK to the tools, and CARGO_TARGET_DIR and LASER_CACHE_DIR
to writable scratch paths. Cargo uses the locked offline workspace.
Python 3, rustc, kmutate, Node and the native and Wasm linkers must be
on PATH. Build products and full logs go to
`$CARGO_TARGET_DIR/vnext-work`. The committed gzip file is UTF-8 JSON
Lines. Each object names its test, operation, available input and answer.

The check rebuilds the recordings against stock Rust. It requires the
same vectors, all K arms and Wasm, the million-input scanner comparison,
the adapter controls and the mutation ledger. It compares the names and
outcomes of the unmodified assigned tests and one dependent on both
builds. Both vNext runs exit 101 at this pin. The comparison can succeed
with those four failures present. See NOTES.md for the failure messages
and evidence.json for the commands, counts and scope.

## Ownership and size

* K scans the source, checks its raw spans and projects runner fields.
  A local K pass verifies a revision and applies one file's ordered
  machine edits. The shared K compile state consumes observed responses
  and K retains the diagnostic order. The syntax group's K query reads
  public tree children and reconstructs source bytes, counts nodes and
  tokens, checks delimiter balance and locates the node at a byte offset.
* Rust supplies the parser's tree, compiler completions, check reports,
  preview and why results, execution state and actual file transaction.
  The integration adapter substitutes only the raw scanner. This is
  partial differential coverage for each file. No file has full replay.
* The three local K files contain 104 lines. The harness has 1,225
  lines including check.sh, replay generators, K test cases and the
  benchmark. The adapter has a further 35 lines in oracle/adapter.
  These counts exclude generated inputs and bindings, shared code,
  copied dependencies, measurements and ledgers. Only the local K
  files are implementation work in this group.
