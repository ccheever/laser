# Contract command group

This experiment keeps shipping Rust. [Coverage](coverage.csv) distinguishes
implemented paths from the target interface below. Stage sibling modules in
scratch as described in [the group plan](../PLAN.md). The entry points
accept UTF-8 argument bytes with u32 boundaries. The session pins the bytes
through completion. K validates input and owns option indices, pending
effects, diagnostic order, publication choices and exit status. The caller
provides disjoint output loans, executes requested OS operations and drops
all loans on return. No reference survives its call.

| Rust path and item | K interface | State and release |
|---|---|---|
| main.rs main, run, usage, print_stdout | cli_main, cli_command_usage, cli_command_stdout | Command owns dispatch, stream and exit. Workspace owns the discovered SDK root. Host owns Windows thread and stdio handles. |
| main.rs previews_cmd, why_cmd, gallery, symbols, sources, types, tests, fmt, fix_uses, lean, check_cmd | cli_main | Command owns argument consumption and job selection. Producer groups retain their graph, edit, report and output leases. |
| build.rs USAGE, PREFLIGHT_USAGE | CLI_BUILD_USAGE, CLI_PREFLIGHT_USAGE | Command ROM |
| build.rs preflight | cli_build_preflight | Command owns target and JSON mode. Admission owns diagnostics. |
| build.rs run, Options, options | cli_build_run, cli_build_options | Command owns argument indices and flags, requests an overlay or widget, releases the session after reporting. |
| build.rs report_all, print_errors, print_warnings, build_entry, build, write_output | cli_build_report, cli_build_step | Command orders diagnostics and sidecars. Driver owns plans and warnings. Publisher owns replacement and rollback. |
| build/ts.rs BuiltTs | CliBuiltTs in shared.lsrk | Command owns the three result IDs until publication. |
| build/ts.rs build, publish_ts | cli_command_ts_build, cli_command_ts_publish | Command owns driver selection, payload decoding and sidecar order. Host owns child and pipes. |
| verify.rs USAGE, run, difftest_command | CLI_VERIFY_USAGE, cli_verify_run | Command owns passthrough order, canonicalization and probe requests, working directory, Cargo argv and status. |
| tests/it/ahead.rs Ahead, load, check | Rust oracle only | Rust owns temporary ledger and app fixtures. Driver must supply compilation results. |
| tests/it/main.rs exact_runner and module list | Rust test registration | Rust test harness owns the module tree. |

Use ./check.sh for verification and ./check.sh bench for paired measurements.
Scaffolding at interface freeze is zero lines.
