# Contract assertions

This group owns the scenario pass in [PLAN.md](../PLAN.md). The table
specifies the target interface. [Coverage](coverage.csv) records the
implemented subset. Counts follow the lead's inventory (newlines plus
one per file, 4,019 here, or 4,015 with wc -l).

| Rust item | K counterpart | State and lifetime |
|---|---|---|
| assert_scenarios::eval_scenarios | cli_eval_scenarios | Scenario owns wrapper, turn count, snapshots, staged writes, derive cache and first failure per scenario. Read the prior snapshot for the whole turn. Commit only conforming writes and roll back on recomputation failure. |
| route_pages::MAX_STATIC_PAGES_PER_ROUTE | CLI_MAX_STATIC_PAGES_PER_ROUTE | Constant, 4096 |
| route_pages::MAX_STATIC_PAGES_TOTAL | CLI_MAX_STATIC_PAGES_TOTAL | Constant, 16384 |
| route_pages::eval_route_pages | cli_eval_route_pages | Scenario borrows the checked file and lowered plan, reserves paths, charges eligible list lengths even for rejected elements, and publishes either ordered errors or the validated map. |
| vnext::PureAssertScope, new, plan, derive_cache | CliPureAssertScope, cli_assert_scope_new, plan, derive_cache | Shared kind 132. Borrow plan lease. Fresh cache per evaluation, retained only across nested data reads. |
| Scope::slot, derive, executable, cut | cli_assert_slot, cli_assert_derive, cli_assert_executable, cli_assert_cut | Scope gates constant reads and refuses execution and cuts. |
| vnext::format_value | cli_format_value | Caller lends value and destination. K owns cursor and formatting. |
| vnext::assert_err | cli_assert_err | Scenario appends diagnostic and span to its error store. |
| vnext::eval_asserts | cli_eval_asserts | Scenario owns operand evaluation order and ordered failures. |
| vnext::previews_json | cli_previews_json | Scenario borrows syntax and publishes options and components in a fresh document. |
| vnext::why_json | cli_why_json | Scenario owns matches and reader traversal over borrowed syntax and types. |
| vnext::why_path_json | cli_why_path_json | Scenario holds the graph lease through partial recovery and copies matches before release. |

## Current boundary

The three source files are partial. These are the running queries
behind the target interface.

| Area | Owned by K | Still owned by Rust |
|---|---|---|
| Route pages | Segment and typed validation, page credit, substitution and encoding, canonical URL keys, literal and redirect reservations, duplicate and cross-route claims, element and collision messages | Plan lowering and VM, table lookup and checks, element dispatch, error IDs and spans, other errors and final map |
| Constant assertions | Slot and derive gates, prefix-order comparison, condition and NaN handling, diagnostic messages, debug strings, number and aggregate formatting | Plan and operand dispatch, scope and cache storage, trap conversion, error records and ordering |
| Scenarios | Turn admission, effect classification, lifted-name ranking, finite and refinement predicates, staged slot handles, write permissions, commit and rollback, snapshot and change messages | AST traversal, substitution, checking and lowering, preconditions, value payloads, VM, recomputation and orchestration |
| Previews | Event validation, option ordering and replacement, JSON quoting and number output, component selection and document writing | Syntax walk, fallback expression Debug, serde_json conversion of result |
| Why | Transitive readers, injection propagation, cycle handling, ordered deduplication | Graph and AST queries, identifier and view edges, spans, caller searches, recovery and JSON publication |

[Integration notes](NOTES.md) give the join order and the actual
per-completion signatures. Each invocation borrows immutable inputs and
disjoint mutable storage. K allocates paths in a persistent word store,
chooses old or staged value handles during a turn and owns temporary
stacks, key indexes and writer positions. Rust supplies backing storage
and releases it after copying results. Writers return a byte length or
a negative failure. A short loan permits retry. A trap discards the
attempt with unknown charge.

The unmodified test files stay Rust. The assigned suite includes a
syntax-only round trip and compiler and editor tests that never reach
a K query. The test row stays at rung 0. No row claims rung 3.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set for the pinned reference. The lane
environment supplies the defaults. The script runs the release build
with Lean, linked Rust oracle, exact vector check, three-arm replay,
Wasm replay in Node, targeted mutations, kmutate audits and both
unmodified suites. It writes [evidence.json](evidence.json) and exits
nonzero on failure, including the stock failures. Raw logs remain in
`$CARGO_TARGET_DIR/assertions`. The two Cargo runs use the lead's
scratch-copy and compiler helpers. Only the copy receives adapter edits.

For individual phases, use `./check.sh differential`, `./check.sh audit`
or `./check.sh suites`. Each writes a phase report in scratch.
`./check.sh bench` alternates optimized Rust and K segment validation
over a fixed mixed corpus and records paired checksums, timings and
peak process RSS in [baseline.json](baseline.json).

The group has 798 lines of implementation K excluding unchanged vendors.
Scaffolding outside that total comprises 1,210 lines in the top level
of oracle (Rust, K tests, Python and JavaScript, excluding vectors)
and 407 lines in oracle/adapter including its installer. Generated
bindings are build output.
