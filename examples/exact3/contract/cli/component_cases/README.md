# Component fixture interface

The seven assigned files are test targets. They export no library API.
The following names are visible within those targets. The tests, fixtures
and assertions stay in Rust. Each replay starts with fresh storage.

| Rust name | K consumer or counterpart | State and release |
|---|---|---|
| compiled_components::exact_runner (crate-visible support module) | test_cli_component_cases_* | The runner owns kernel, data, commands and snapshots. Replay borrows observations for one comparison. |
| reviewed::PROGRAMS | test_cli_component_cases_reviewed_* | Static name and source pairs in the Rust oracle. A case keeps its source alive through both lowering attempts. |
| reviewed::alias_chain | cli_component_alias_chain | K writes into a synchronous byte loan. The caller releases it after comparison. |

## Test dependencies and intended join

| Rust input or operation | K path | Owner |
|---|---|---|
| compiled_components::fixture_source and growth checks | cli_component_growth | Replay owns encoded size comparisons. Driver owns plans. |
| compiled_components::compare and generated_styles candidate search | cli_component_pair and cli_component_style | Replay selects parity checks and decides whether to advance to another candidate. The runner owns the two trees. |
| compile and compile_at_tier, lower and lower_inline | cli_compile_begin, cli_compile_resume and pending cli_compile_at_tier | Driver owns checked source, plan and diagnostic leases. Each tier gets a separate turn. |
| it::compose and it::unused_components | cli_diagnostics and cli_diagnostic_push | Replay owns a fresh diagnostic suffix. A refusal preserves order. |
| it::child_state_lifetime | cli_component_turn | Replay owns live child values and publishes only committed edits. The runner supplies resource replies. |
| it::child_derive_costs | cli_source_map_component_code_costs | Locations owns name grouping, expansion charges and residual code. The map and plan remain pinned through each read. |

The driver directory currently contains its assignment ledger. No
end-to-end compilation claim is possible until its producers land.
A recorded completion can exercise the consumer independently.
Use the physical line counts from the lane brief in coverage.csv.

## Measurement plan

Measure the 50-to-400-use growth predicate over identical recorded
sizes in optimized Rust and K. Alternate first position, retain raw
samples and compare outputs. Report process memory separately.
This measures only the comparison, excluding compilation and encoding.
