# Hourly artifacts

The following interface is the implementation plan. See coverage.csv for
the actual cutover boundary. All K function names carry the prefix
`lo_artifacts_`. Group operations use the ordinals in ../PLAN.md.
Synchronous calls borrow inputs until return. Scratch is unpublished on
failure. A successful result transfers its backing bytes to the caller.

| Rust item | K entry or row | Owner |
|---|---|---|
| planned_private_targets | private_targets (7) | Dispatch lends jobs across tiers, K unions sorted IDs per target |
| Plan, runs, build_cpu, Default, Clone | LoPlan | plan retains executable snapshots, tool environment, documentation and accumulated build CPU through last execution |
| Plan::key, check_key | key | parser owns normalized command and sorted environment, caller owns JSON result |
| Plan::cacheable, for_command | cacheable, for_command | clone retains snapshots, replaces arguments and resets CPU |
| Plan::build, execute | step (1) | plan publishes runs after build, process owns live handles through waits |
| option_values | options | caller retains argument bytes, K selects ordered subranges |
| undeclared, shared_writer, guard_declared | policy | K decides from borrowed unit and workspace data |
| Guard, new, directory, own_target | LoGuard, step (4) | guard owns temporary directory, PATH, private target and child registry |
| inherited_target, shared_build_directory, native_cache, reserve_caches | caches | guard owns inherited target and reservation flags |
| prebuilt, publishes, shared_products, simulator, simctl_trace | LoGuard | guard retains resource names and trace path |
| Guard::is_private_workspace_build, prepare | parse, step (5) | guard publishes binaries after success |
| Guard::counts, shell_command, shell, finish, Drop | counts, step (6,4) | guard drains children before release, process performs effects |
| Step, joined, assignments, words, steps | LoStep, steps | K owns ordered token and separator tables |
| chained_bun_steps | chain | K quotes each standalone command |
| Targets, Default, new, add | targets | K indexes member directories and target kinds per manifest |
| TestEvidence, Default, required, satisfied | LoTestEvidence, evidence (2) | K owns filters, harnesses and summaries until verdict |
| needs_test_evidence, refuse_empty_tests | needs, evidence | K decides success, code and diagnostic, caller retains log |
| libtest_count | count | K parses and sums counts |
| Workspaces, check, shell_prepare, mismatched, Clone, Default, Debug, PartialEq | LoWorkspaces | unit owns optional roots and mismatch flag, Rust displays projection |
| relative_manifest | relative | K normalizes components in loaned bytes |
| identify | step (3) | K selects manifests and assigns roots, host lends filesystem and process completions |
| directory (workspace_directory) | directory | K frames SHA-256 input and writes lowercase hex |

Run `bash check.sh` with the lane environment and RUST_TREE pointing
to the pin. `bash check.sh bench` measures libtest count over repeated
logs, with identical inputs, totals and optimized builds. Compare paired
elapsed times, control spread and memory. A noisy tie leaves Rust in place.
