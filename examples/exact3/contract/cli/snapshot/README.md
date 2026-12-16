# Snapshot group

This is the interface contract for the snapshot part of the CLI. The table
includes planned operations. See coverage.csv and NOTES.md for implemented
bodies. Stage the CLI schema first, then group modules and finally replays.
A pass borrows pinned rows for one call. Only the snapshot store can publish
an entry or release its uncommitted rows. A failed attempt publishes ordered
diagnostics instead. The caller owns output loans and releases the returned
plan after publication. Paths and host handles stay with the filesystem
executor until cleanup completes.

| Rust item under snapshot | K interface | State and responsibility |
|---|---|---|
| PROPS_SLOT, STATE_SLOT | CLI_PROPS_SLOT, CLI_STATE_SLOT | Immutable slot names |
| VIEWPORT_SLOT, CONFIGURATION_SLOT | CLI_VIEWPORT_SLOT, CLI_CONFIGURATION_SLOT | Immutable injection names |
| admits, admits_prop | cli_snapshot_admits, cli_snapshot_admits_prop | Immutable style bit and property ID membership |
| local_image | cli_snapshot_local_image | Borrowed expression, local path rules |
| activities::compile_activity | cli_compile_activity | Stage named slots, validate preview, commit one plan |
| activities::state_schema, shape_digest | cli_state_schema, cli_shape_digest | Activity owns ordered field projection and digest scratch |
| activities::payload_bytes | cli_payload_bytes | Activity owns encoded budget and refusal |
| entry::Entry { declaration, plan, admission } | CliEntry | Snapshot owns all three IDs together |
| entry::Declaration { Widget, Activity, Watch } | CliEntryDeclaration | Snapshot holds a lease on the selected manifest row |
| Declaration::kind, source | cli_declaration_kind, cli_declaration_source | Static names or borrowed watch path |
| entry::EntryPlan, RenderEntry | plan/sites tuple, CliRenderEntry | Staged plan and optional mapping, borrowed entry arguments |
| entry::compile, compile_file | cli_snapshot_compile, cli_snapshot_compile_file | Snapshot owns reachable file, wrapper and typed preview until decode |
| entry::compile_entries, compile_entries_for_build | cli_compile_entries, cli_compile_entries_for_build | Snapshot selects manifest entries, accumulates issues and commits ordered map |
| entry::inspect_entries, admitted_source_plan | cli_inspect_entries, cli_admitted_source_plan | Synchronous visitor or completion, retained admission and source leases |
| entry::entry_build_warnings | cli_entry_build_warnings | Snapshot selects mapped or original warning locations |
| entry::write_entries | cli_write_entries | Snapshot orders registry and plan requests, publisher owns replacement |
| refresh::entries | cli_entries | Manifest read followed by snapshot compilation |
| refresh::check_refreshes | cli_check_refreshes | Isolated data instance, discard pending continuation once |
| refresh::bake_app, bake_app_with_warnings | cli_bake_app, cli_bake_app_with_warnings | Release refresh state before driver bake, forward warnings on request |
| refresh::source_plan | cli_source_plan | Separate builder owns merged source types without editing the app |
| paragraphs::check, inline::check | cli_snapshot_paragraphs, cli_snapshot_inline | Attempt-local run counts, preview tree walk and ordered issues |
| values::literal, attribute, variants, tree | cli_snapshot_literal, cli_snapshot_attribute, cli_snapshot_variants, cli_snapshot_tree | Expression alternatives, style precedence and family limits |
| activities::compile_file, placements, write | cli_activity_file, cli_activity_placements, cli_activity_write | Placement roots, generated artifacts and registry order |

Run `./check.sh` with the port environment and RUST_TREE set to a disposable
Exact3 tree. The named benchmark for `./check.sh bench` is a full traversal
of StyleId::ALL and PropId::ALL in declaration order after warming Rust's
schema cache. Report paired elapsed nanoseconds, identical admitted counts
and incremental heap traffic in the measured loops. Retain shipping Rust.

## Implemented operations

| K module | Implemented work | Boundary |
|---|---|---|
| admission, images | Style and property lookup and local path, template and ternary validation | Rust lends wire IDs or a preorder expression stream |
| entry, tree | Component closure, simultaneous run and link counts | Rust enumerates names, edges and syntax events |
| inline, refresh | Half-point proposals, leaf classification, counter updates and acceptance, answer actions and exact refresh error bytes | Rust supplies evaluated props, answers and typed mismatch detail |
| payload | Typed envelope escaping, numeric widths, cumulative budget and refusal charge | Rust supplies the decoded JSON value tape and formats the final charge |
| activity_schema, placements | Canonical JSON Schema, SHA-256 shape ID, selection and interning of all eight placement roots | Rust locates the state type, lends validated rows and materializes the returned Value or slots |
| declarations | TypeScript State, Attributes and ContentState including quoted names, lists, enums and nullable types | Differential only. Rust still writes the files in the integrated suite |
| pipeline | Ordered batch, admission selection, cancellation, rollback, discard and release order | K-only tests with supplied completions. No integration claim |

The names in the first table describe the intended interface. Operations
outside this second table still belong to Rust. For example the slot
constants, general entry compilation and source_plan have no connected K
implementation. [NOTES.md](NOTES.md) identifies the remaining work by row.

## Running and interpreting the check

Run `./check.sh` from this directory after setting the environment in the
brief, including RUST_TREE, CARGO_TARGET_DIR and the pinned toolchain.
Build output, generated tests, the scratch Cargo copy and logs use
`$CARGO_TARGET_DIR/cli-snapshot`. The check imports the group's shared
schema, agent/values.lsrk and unchanged files from the CLI base vendor.
The other modules are independent. Stage text and number before images
and payload, and the base JSON and SHA dependencies before values and
the two activity writers. Stage refresh and the shared records before
pipeline. The Rust tree supplies oracle inputs only.

The check compares regenerated Rust transcripts byte for byte, then
runs laser test and the same predicates in Node on wasm32. It checks
the current compiler, imported K, inputs and mutation tool before reusing
a sample. Set CLI_FRESH_MUTATIONS=1 to repeat all seeded faults. Each
sample has at most 40 faults. The normal check also runs the unmodified
contract and exact-agent-mcp suites on two copies of the same source
tree, with test opt-level 2 and debug info disabled on both sides.
The second pass changes production bodies only. It compares the complete
multiset of package, case and outcome, including ignored tests. A match
can coexist with stock failures. See [research.md](research.md).

The adapter uses generated bindings in an external Rust library. A second
version for the CLI unit-test binary supports tracing and negative controls.
For every installed K export the harness skips the call and separately
overwrites its answer after the call. Each must break a snapshot test.
This independently checks use of the returned value even for a function
that also edits a destination. The dependent runs with the regular library.

Scaffolding counts exclude generated code, shared runners and vector data.
There are 1,092 lines of group Rust and Python oracle code, 107 lines of
private K tests and 388 lines under oracle/adapter (236 Rust and 152
Python). None of these lines count toward the Rust coverage total.
