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
| vnext::PureAssertScope, new, plan, derive_cache | CliPureAssertScope, cli_pure_new, plan, derive_cache | Shared kind 132. Borrow plan lease. Fresh cache per evaluation, retained only across nested data reads. |
| Scope::slot, derive, executable, cut | cli_pure_slot, cli_pure_probe, host VM hooks | K gates constant reads. The host VM refuses execution and cuts. |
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
| Route pages | `cl_compile_route_pages_plan` selects the first pure pages attribute per row, skipping rows whose first pages attribute is external. `cli_pages_step` drives lowering and evaluation requests, row and enum lookup, list charges, URL reservations, item leases, final table verification request and publication. K reserves folded keys in `cli_page_claim`, stores VM results, indexes strings with `cli_page_list` and resolves the output row with `cli_page_lease`. `cli_pages_diagnostic` writes pass, ID and message. | Checked file, external-call tags, repeated selection during lowering and plan publication, evaluator and trap detail, route table implementation, spans and materialization of the Rust map |
| Constant assertions | `cli_assert_step` controls operand order, budget failures and diagnostics. `cli_constant` runs the shared scope and memo, `cli_payload_put` stores its values and `cli_report` publishes each diagnostic. K compares and formats typed prefix values, including NaNs. | Plan, evaluator, ABI conversion, host restrictions, trap details and conversion to public errors |
| Scenarios | `cli_turn_step`, `cli_turn_binding` and `cli_turn_error` handle budgets, preconditions, arguments, action and expectation order, binding names and step errors. `cli_machine` drives the shared scenario and dispatches six VM operations. K also classifies effects, ranks lifted names, checks refinements, owns committed and staged slot bytes, compacts candidate snapshots, schedules derives, stores their values, commits or rolls back and renders changes. | AST walks, substitution, checking and lowering, VM steps and execution, argument conversion, conformance checks and error spans |
| Previews | Event validation, option ordering and replacement, JSON quoting and number output, component selection and document writing | Syntax walk, fallback expression Debug, serde_json::Value conversion of result |
| Why | `cli_why_step` orders read and overlay requests and handles partial recovery. K owns alias lookup, recovery text selection and primary and related file resolution. `cli_span_label` selects and renders the file and coordinates. `cli_why_select` checks bare, member and API queries. `cli_why_refs` collects sorted, distinct names from identifier and call events. `cli_link_index` and `cli_link_query` intern byte keys. `cli_component_links` builds both indexes once per query and publishes component IDs grouped by spelling in declaration order. K also computes transitive readers, injection propagation, cycle handling and ordered deduplication. | Filesystem, graph and AST providers, event projection and view edges, caller searches and serde_json::Value assembly |

The [shared operations](seams.lsrk) and [query functions](provenance_pass.lsrk) import ten shared modules
and the schema from the CLI lead. The build stages the exact originals
and paths/workspace_policy.lsrk as siblings in scratch. The [lead notes](../LEAD-NOTES.md) describe
the provider contracts. The older scalar cache and scenario controls
remain covered by differential tests. The adapted VM now uses the
shared records instead of those controls.

The [link probes](repro/README.md) identify missing providers and their
affected source ranges. They stay outside the production join.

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
a K query. The test row stays at rung 0. Six of ten cases reach this group. No row claims rung 3.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set for the pinned reference. The lane
environment supplies the defaults. Supply K_PIN or LASER_PIN and either
KPORT with the reference pin file or EXACT3_PIN. Use an offline Cargo
cache, kmutate, Node, npm, Rust and the pinned Laser and Lean binaries. The script runs the release build
with Lean, linked Rust oracle, exact vector check, three-arm replay,
Wasm replay in Node, one million generated iterations, one early
return per generated K binding, changed shared answers, targeted mutations, kmutate audits and both
unmodified suites. It then runs the linked suite controls and the
repository gate. The suite also changes each diagnostic producer’s ID and changes the file, provider list, route owner and slug after successful calls. It writes [evidence.json](evidence.json) and exits
nonzero on a comparison, control, build or gate failure. The suite
gate requires equal test counts, failed names and panic locations.
Both raw Cargo exits and the baseline failures remain in evidence.
An equal nonempty failure set still prevents rung 3. Raw logs remain in
`$CARGO_TARGET_DIR/assertions`. The two Cargo runs use the lead's
scratch-copy and compiler helpers. Only the copy receives adapter edits.

For individual phases, use `./check.sh differential`, `./check.sh audit`,
`./check.sh suites` or `./check.sh gate`. Each writes a phase report in
scratch. `./check.sh k` verifies, builds and runs both the three-arm tests
and Wasm comparisons against the committed vectors without a Rust tree.
See [the audit response](AUDIT-RESPONSE.md) for observed calls and limits.
`./check.sh bench` alternates optimized Rust and K segment validation
over a fixed mixed corpus and records paired checksums, timings and
peak process RSS in [baseline.json](baseline.json).

The 17 implementations and one local record file total 1,935 lines of K
excluding unchanged vendors and the lead’s shared files. The top-level oracle has 4,049 lines of
scaffolding excluding vectors and retained results. The adapter has 1,144
lines, including its installer. Generated bindings are build output. Numeric payloads
cross the ABI as raw bits. The oracle compares NaNs by class and checks
the language's NaN equality and the rendered diagnostics separately.

## Mutation reuse

The default check matches the current per-file replay against
[recorded runs](oracle/retained.json) by SHA-256. It hashes the module,
the compiler pin, the generated K tests with selected vector inputs,
the replay scripts, the imported siblings and all vendored K files.
For typed payload arrays it also checks the Wasm probes. A different
pin invalidates the result even if the K text did not change.
To force a single sweep use `./check.sh audit links.lsrk`.
The fast command runs that module's tests as checked Wasm. Survivors
go through the three-arm runner and any module-specific controls.
The [targeted checks](oracle/targeted.py) also key on the particular
edit and replay code. [Recorded refusals](oracle/targeted.json) name the failing tests. Binding omissions, substitutions and Rust-only
answers run against the current binaries every time.
