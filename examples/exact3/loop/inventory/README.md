# exact-loop inventory

Run `bash check.sh` with the environment in ../../PORTING.md. The group
borrows the frozen declarations from ../types.lsrk. See NOTES.md for
wire conventions and coverage.csv for what actually lands. Names below
omit the lo_inventory_ prefix and include planned entries.

| Rust surface | K counterpart and lifetime |
|---|---|
| build::implementation_key, sources, main | implementation, step 5. Build owns sorted relative paths and file loans through publication of the hex key and Cargo directives. |
| lib::under, validate_path, table_error | under, validate, extension. Caller lends UTF-8 and owns the returned diagnostic. |
| lib::read_json, write_json | cache, step 6. Invocation owns the read result or temporary until publication or cleanup. Payload schemas belong to each consumer. |
| lib modules checks, hourly, hourly::defects, measure, owners, pieces, queue, units | Namespaces map to checks, dispatch, defects, cli, policy, policy, queue and units respectively. No inventory state. |
| lib reexports reap_child_groups, gate, gate_report, AppendLine, Finding, GateOptions, GateReport, Pass, Verdict, BUILD_FILES | process and gate own these operations, rows and constant. |
| tree::Input including executable, fingerprint, link, fixture, oid, visit, bytes, Inputs, LinkTargets | LoInput rows, tree_entry, digest, count and blob. Invocation owns the frozen name index, links and once-published bytes until snapshot release. |
| tree::inventory, inventory_with, resolve_link, prefetch, stat_changes | step 1, tree_entry, tracked, blob, stat. Work owns the listing, inventory owns batch scratch and publishes completed reads individually. |
| tree::sync_snapshot | step 2, snapshot. Invocation retains the directory and decides removal, creation and permissions. |
| tree::digest, content_key | digest, content. Caller owns ordered loans and receives the hex digest. |
| work::Counts, Work::add, counts, listing, capture, capture_lossy | LoCounts in Rust field order, LoWork, count, listing, capture. Work owns debug counters and successful tree listings. Process owns execution. |
| Work test fields discovery_elapsed, seed_exhaustive_reads, fixture_processor_bounds, fixture_unit_commands, seed_extra_confirmations, replay_workers, seed_replay_scans, seed_apple_trace_scans | Test driver lends these fixture controls to the corresponding group. |
| work::count_selection, SelectionCounts, SelectionWork::counts, closures, dependency_edges, path_checks, steps, cargo_input_probes, projection_builds | LoSelectionCounts in field order. Test owner synchronizes independent counters. |
| lock::Graph, graph, project, projection | graph, project (operation 3). Invocation retains checked keys and edges. Each query owns reachability scratch and output bytes. |
| lockfiles::input, check, check_runs, command | input, step 4. Check job owns unique lock order, before image, attempts and accumulated failures. Host executes requested operations. |
