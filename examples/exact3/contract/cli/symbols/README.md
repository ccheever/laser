# Contract navigation

This group owns the five symbols modules and case capture for two integration modules.
Run `./check.sh` with the port toolchain, `RUST_TREE` pointing at the pinned
Exact3 checkout and the two cache directories set. Use `./check.sh bench` for
paired timings. Shipping Rust remains the reference.

## Interface and ownership

These are the target interfaces. See coverage.csv for the implemented subset.
The general pass consumes pinned source, syntax and checked type leases.
Only the symbol store may publish definitions, edges, elements and shape text.
It releases transient indexes and lookup state when the call ends. A caller
holds the resulting JSON and ordered diagnostic IDs until it releases the result.

| Rust item | K counterpart | Owner |
| --- | --- | --- |
| symbols_json | cli_symbols_json | Fresh context, symbol graph, exact name selection and local edge numbering |
| editor_symbols_json | cli_editor_symbols_json | Same owner, adds types, reachable shapes and unfiltered elements |
| PartialSymbols, json, errors | CliPartialSymbols, json, errors | Shared kind 123 holds a text ID and ordered error list ID |
| symbols_in | cli_symbols_in | Session lends overlays, driver supplies load and check results, symbols chooses recovery |
| hints::authored_action_hint and re-export | cli_authored_action_hint | Refusal walk owns shadow stack, candidate and related locations |
| elements::Element, Resolver::element, elements::write | CliElement, cli_symbol_elements | Kind 124, writer owns filtering, retained spans and JSON |
| partial::Shadow, hides, shadows | CliShadow, cli_symbol_hides, cli_symbol_shadows | Kind 125, per-file recovery owns refused names |
| partial::declared, file_by_file | cli_symbol_declared, cli_symbol_file_by_file | Recovery owns exclusion order, resets and source selection |
| types::Aliases, aliases | cli_symbol_aliases | One alias set per checked shape table |
| Resolver::typescript, shape_typescript, fn_typescript | cli_symbol_typescript, cli_symbol_shape_typescript, cli_symbol_fn_typescript | Resolver borrows checked types and emit printer, owns discovered names |
| Resolver::member_types, types::write | cli_symbol_member_types, cli_symbol_shapes | Symbol store owns member attachments and ordered shape bodies |

Join the group after driver and emit as in the [plan](../PLAN.md).
All integer IDs and offsets are u32. Absent IDs are 0xffffffff.
Writer results use the plan's i64 convention. A failed attempt publishes
nothing. The caller discards the output loan or retries with more space.

The first benchmark is editor element projection from authored attributes,
including JSON emission. Compare exact output before timing, alternate
optimized builds, retain raw samples and a Rust repeat as a noise control.
Use the median paired change and order statistics. A tie cannot justify adoption.
