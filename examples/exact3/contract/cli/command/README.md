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
| build.rs run, Options, options | cli_build_run, cli_build_options | K owns argument offsets, flags and subsequent build requests. Rust lends the input, retains producer payloads and releases the session after reporting. |
| build.rs report_all, print_errors, print_warnings, build_entry, build, write_output | cli_build_report, cli_build_step | Command orders diagnostics and sidecars. Driver owns plans and warnings. Publisher owns replacement and rollback. |
| build/ts.rs BuiltTs | CliBuiltTs in shared.lsrk | Command owns the three result IDs until publication. |
| build/ts.rs build, publish_ts | cli_command_ts_path, cli_command_ts_request, cli_command_ts_reply, cli_command_ts_build, cli_command_ts_publish | K selects a Unix candidate, filters plan sources, encodes JSON, decodes Ok replies and bytecode and orders sidecar IDs. Rust retains OS calls, refusal diagnostics and the publication provider. |
| verify.rs USAGE, run, difftest_command | CLI_VERIFY_USAGE, cli_verify_run | Command owns passthrough order, canonicalization and probe requests, working directory, Cargo argv and status. |
| tests/it/ahead.rs Ahead, load, check | Rust oracle only | Rust owns temporary ledger and app fixtures. Driver must supply compilation results. |
| tests/it/main.rs exact_runner and module list | Rust test registration | Rust test harness owns the module tree. |

## Reproduction

From this directory run `./check.sh` with the environment described in
[PORTING.md](../../../PORTING.md). Use a dedicated Cargo target directory.
The script creates an isolated test tree there. It records both the stock
and overlay results, runs each stack probe separately and checks for
regressions. Inspect the actual suite exits in [evidence.json](evidence.json).
Passing the comparison cannot qualify this partial overlay for rung 3.

Use `./check.sh bench` for paired options measurements. After the suite
run, `python3 oracle/integrated_bench.py` times usage, warning and TS fixture builds
with the same scratch outputs. It requires a Unix host. Both experiments
retain shipping Rust. See [research.md](research.md) for limitations.

## What runs

Nine handwritten K modules implement the operations identified in
[coverage.csv](coverage.csv). See [NOTES.md](NOTES.md) for storage and
effect protocols. The Unix CLI reads K's argument offsets for accepted
jobs and uses the selected stream and exit status on terminal paths.
Build requests flow through cli_build_step. The CLI calls K to frame
JSON diagnostics, drive verify and prepare the TypeScript exchange.
Rust still handles live compiler results, refusal diagnostics and
publication. Windows process behavior is untested.

Each live entry has two controls. A replacement returning the default
value before calling K must fail. A separate installed CLI probe changes
one output after a successful K call. Substituting the stock answer must
lose that change. The vocabulary join and the seven [producer
probes](repro/README.md) run separately from the integrated suite.

Counts exclude generated ABI bindings, upstream tooling, vendored code
and the standalone blocker probes.

| Material | Lines |
|---|---:|
| Harness and test generators | 1,895 |
| Adapter and installer | 526 |
| check.sh | 10 |
| Rust observation rows | 474 |
