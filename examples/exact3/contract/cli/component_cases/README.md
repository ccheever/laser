# Component fixture interface

The seven assigned files are test targets. They export no library API.
The following names are visible within those targets. The tests, fixtures
and assertions stay in Rust. Each replay starts with fresh storage.

| Rust name | K consumer or counterpart | State and release |
|---|---|---|
| compiled_components::exact_runner (crate-visible support module) | `test_cli_component_cases_*` | The runner owns kernel, data, commands and snapshots. Replay borrows observations for one comparison. |
| reviewed::PROGRAMS | `test_cli_component_cases_parity_*` and `cli_component_request` | Static name and source pairs in the Rust oracle. A case keeps its source alive through both lowering attempts. |
| reviewed::alias_chain | cli_component_alias_chain | K writes into a synchronous byte loan. The caller releases it after comparison. |

## Test dependencies and join

| Rust input or operation | K path | Owner |
|---|---|---|
| compiled_components::fixture_source and growth checks | cli_component_growth | Replay owns encoded size comparisons. Driver owns plans. |
| compiled_components::compare and generated_styles candidate search | cli_component_pair and cli_component_style | Replay selects parity checks and decides whether to advance to another candidate. The runner owns the two trees. |
| compile and compile_at_tier, lower and lower_inline | cli_compile_begin, cli_compile_resume and pending cli_compile_at_tier | Driver owns checked source, plan and diagnostic leases. Each tier gets a separate turn. |
| it::compose and it::unused_components | cli_diagnostics and cli_diagnostic_push | Replay owns a fresh diagnostic suffix. A refusal preserves order. |
| it::child_state_lifetime | cli_component_turn | Replay owns live child values and publishes only committed edits. The runner supplies resource replies. |
| it::child_derive_costs | cli_source_map_component_code_costs | Locations owns name grouping, expansion charges and residual code. The map and plan remain pinned through each read. |

The driver directory currently contains only its assignment ledger. No
end-to-end compilation claim is possible until its producers land.
A recorded completion can exercise the consumer independently.
Use the physical line counts from the lane brief in coverage.csv.

## Measurement plan

Measure the 50-to-400-use growth predicate over identical recorded
sizes in optimized Rust and K. Alternate first position, retain raw
samples and compare outputs. Report process memory separately.
This measures only the comparison, excluding compilation and encoding.

## Running

Source the supplied environment and set RUST_TREE to the pinned
Exact3 checkout. From here run `./check.sh`. This builds with
`cargo test --offline --locked`, checks the test inventory and
compares the captured inputs with the linked Rust library. It then
tests the joined K on all three native arms, executes the same
replays on wasm32, validates mutation evidence and compares the
stock and adapted suites. Set CARGO_TARGET_DIR and LASER_CACHE_DIR
to dedicated build directories. Scratch is under
`$CARGO_TARGET_DIR/component`.

* `./check.sh replay` uses the committed vectors with no Rust checkout.
* `./check.sh differential` also checks Rust capture and the five
  known failing verdicts against the current unmodified test binaries.
* `./check.sh bench` measures the predicate in the table above.
* `./check.sh capture` refreshes only Rust observations. Review the
  changes before accepting new reference data. The check never
  derives a fixture answer from K.

The test copies log source strings, lowered outcomes, paired decisions,
style observations, counter traces and cost answers to
`oracle/trace.jsonl.gz`. The original test binaries run separately.
The five failed assertions stop the affected tests at the original
point of failure. See `evidence.json` for output. Each observation
is scoped to one case. No test state is shared between turns.

For the supplemental library comparison each standalone compiler input
uses the same public entry point. The sources of the paired lowerings
also run as explicit Defs and Inline text. These extra tier calls test
the schedule on the source bytes. They cannot reconstruct the package,
font or design context of a path compile. Compare every byte of the
encoded plans, refusals and ordered cost tuples before crediting the
adapter. The full suite additionally runs the original path compiles.
The two suites use the same disposable tree. The raw output is stored in
`oracle/stock.log.gz` and `oracle/adapted.log.gz`. Test files are checked
against the pin before each run. The main check rejects new named
failures. A matching stock failure does not earn rung 3.

## Ownership limits

K chooses the pass order and terminal state and publishes the diagnostic
prefix. Rust performs parsing, analysis, rewrites, lowering and file I/O.
The component comparison in K chooses between refusal, byte comparison,
exploration and authored replay. Rust runs the selected scene workload
and supplies the observations. K tracks a single integer child counter
per caller-provided identity. Rust still determines which child owns a
row and which events are delivered. The cost implementation belongs to
locations. This group borrows its K file unchanged at the join, along
with the shared compile and diagnostic records. The external base files
in vendor/base are verified against the newest published snapshot.

## Scaffolding

The Rust oracle and supplemental tests occupy 269 lines including
the 40-line benchmark. The text adapter uses 106 Rust lines and
68 lines of Python installation code. The other Python harness files
total 659 lines, alongside the 9-line launcher, 8-line Wasm host and
33 lines of K control tests. It reuses the sibling locations
forwarder in scratch. The remaining capture, replay and verification
scripts and private K controls are scaffolding. None of those lines,
the generated bindings or the vendored base count toward Rust coverage.
