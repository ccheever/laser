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
| main CST cases | cli_vnext_scan, cs_cst_query and syntax CST producer | The fixture owns source bytes through the last raw span. Syntax owns grammar events and tree assembly. |

The adapter uses cli_vnext_page for scan_raw. K owns the token boundaries,
byte position, line, column and decimal context. The host lends page and
template buffers and copies complete results to the returned Rust vector.

The driver and edits directories currently contain assignment ledgers only.
A planned entry in this table does not establish coverage. See coverage.csv
for the evidence level and NOTES.md for outstanding joins.

## Running the comparison

Source the port environment, then set RUST_TREE to the pinned Exact3
reference. The lane environment provides K_PIN, EXACT3_PIN, LASER,
LASER_LEAN_CHECK, RUSTUP_TOOLCHAIN, CARGO_TARGET_DIR and LASER_CACHE_DIR.
A standalone checkout can supply the same variables directly. Use Python
3.9 or newer, rustc, Cargo, Node, the native and Wasm linkers and the
pinned offline Cargo dependencies. Run these commands from this group.

| Command | Purpose | Output under `$CARGO_TARGET_DIR/vnext-audit` |
|---|---|---|
| `./check.sh` | Capture Rust, verify K, compare generated inputs, run adapter controls and both Cargo builds | `full/evidence.json` and suite logs |
| `unset RUST_TREE` followed by `./check.sh k-only` | Replay committed vectors and build K using no Rust sources | `k-only/evidence.json` |
| `./check.sh bench` | Measure paired text projections and peak resident bytes | `bench/bench.csv` and `bench/memory.json` |
| `./check.sh sweep` | Use kmutate for each changed local implementation or replay | `sweep/*.tsv` for changed subjects |

Checks leave the checkout untouched. Review changed sweep records, account
for each survivor and copy the reviewed ledgers into oracle before running
the full check. For an evidence update, compare the scratch results with
the committed evidence and copy the reviewed files separately. The normal
check verifies the recorded sweep inputs and never starts a fresh sweep.
The committed gzip file is UTF-8 JSON Lines. Each object names its test,
operation, available input and answer.

The check rebuilds the recordings against stock Rust. It requires the
same vectors, all K arms and Wasm, generated differential comparisons,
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
* The four local K files contain 157 lines. The harness has 1,848
  lines including check.sh, replay generators, K test cases and the
  benchmark. The adapter has a further 58 lines in oracle/adapter.
  These counts exclude generated inputs and bindings, shared code,
  copied dependencies, measurements and ledgers. Only the local K
  files are implementation work in this group.
