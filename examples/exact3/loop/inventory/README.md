# exact-loop inventory

Run `bash check.sh` with the environment in ../../PORTING.md. The group
borrows the frozen declarations from ../types.lsrk. See NOTES.md for
wire conventions and coverage.csv for what actually lands. Names below
omit the lo_inventory_ prefix. The rows describe the public interface and the private operations needed by the other groups.

| Rust surface | K counterpart and lifetime |
|---|---|
| build::implementation_key, sources, main | implementation (UTF-8), step 5 (native names). Build sorts raw relative paths, renders lossy hash names and holds file loans through publication of the hex key and Cargo directives. |
| lib::under, validate_path, table_error | under, validate, format_error. Caller lends UTF-8 and owns the returned diagnostic. The TOML visitor supplies the raw and rendered error. |
| lib::read_json, write_json | cache, step 6. K schedules read and write visitors and owns the temporary through publication or cleanup. Payload schemas belong to each consumer. |
| lib modules checks, hourly, hourly::defects, measure, owners, pieces, queue, units | Namespaces map to checks, dispatch, defects, cli, policy, policy, queue and units respectively. No inventory state. |
| lib reexports reap_child_groups, gate, gate_report, AppendLine, Finding, GateOptions, GateReport, Pass, Verdict, BUILD_FILES | process and gate own these operations, rows and constant. |
| tree::Input including executable, fingerprint, link, fixture, oid, visit, bytes, Inputs, LinkTargets | tree_entry, digest, count, pending and blob. K publishes an ordered chain and maintains the sorted input index with insert_input and find_input. Rust retains the fixture constructor, accessors, payload loans, visit closures and once-published bytes until snapshot release. |
| tree::inventory, inventory_with, resolve_link, prefetch, stat_changes | step 1, tree_entry, tracked, pending, batch_argv, blob, stat. Work owns the listing. K picks pending objects and checks replies. The host owns the temporary directory and publishes completed reads individually. resolve_link and step 1 share K path component matching. Rust supplies canonicalize and OS error text. |
| tree::sync_snapshot | step 2, snapshot. K decides per-path removal, creation and permissions. directories drives the directory cursor stack and cleanup. The host provides OS handles. |
| tree::digest, content_key | digest, content. Caller owns ordered loans and receives the hex digest. |
| work::Counts, Work::add, counts, listing, capture, capture_lossy | count, tally, listing, store, capture. K adds the selected deltas and manages sorted listing storage and Git argv. Work lends LoCounts fields in Rust order. Rust retains the debug closures, owner and process calls. |
| Work test fields discovery_elapsed, seed_exhaustive_reads, fixture_processor_bounds, fixture_unit_commands, seed_extra_confirmations, replay_workers, seed_replay_scans, seed_apple_trace_scans | Test driver lends these fixture controls to the corresponding group. |
| work::count_selection, SelectionCounts, SelectionWork::counts, closures, dependency_edges, path_checks, steps, cargo_input_probes, projection_builds | selection, field numbers 0 through 5 in LoSelectionCounts order. K drives snapshot reads and retries. Rust projects the test API and issues relaxed atomic operations. |
| lock::Graph, graph, project, projection | graph, project (operation 3). K maintains sorted keys, resolves dependency prefixes and retains edges. Each query owns reachability scratch and output bytes. |
| lockfiles::input, check, check_runs, command | input, step 4, report. K owns lock order, before image, attempts, failures, UTF-8 errors and typed report events. Host executes requested operations. |

## Reproduction and limits

Run `bash check.sh` here with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE as in PORTING.md. Use a disposable build
target. The driver creates stock and adapted workspaces, prepares an
indexed copy for the ignored case and runs the selected original tests.
Run `bash check.sh build` for the two K libraries without RUST_TREE.
Run `bash check.sh bench` for six raw Cargo input classification pairs.
The inventory check does not change pinned sources or shared declarations.
The K build uses order, the frozen types and vendored snapshot 007.
The process visitor can use the projection described in NOTES.md.

The harness occupies 2,726 lines including check.sh and the top-level
oracle Rust, Python, JS and K sources. The Rust adapter fragments in
oracle/adapter occupy another 1,025 lines. Neither count includes generated
bindings, data or production K. Rust supplies consumer-specific serde
visitors and turns the lock report events into serde_json::Value. It
also supplies OS calls, OS error text, backing storage for borrowed
inputs and the shared atomic cells. See research.md for capacity and
compatibility limits. No rung 3 claim is made.

The disposable test overlay compiles copies of the Rust methods under
a test-only stock module. The fixed lists in oracle/controls.py require
each binding and each step operation. The driver traces the public cases
reaching each binding. It tests a skipped call, an altered result and
substitution of the stock cases that reach that binding. Only this last
route should keep passing with the altered K result enabled. See the
rust_substitutions field in evidence.json for the exact mapping.
