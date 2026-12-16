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
| types::signature | cli_symbol_signature | Writer owns parameter spelling and return syntax |
| Resolver::member_types, types::write | cli_symbol_member_types, cli_symbol_shapes | Symbol store owns member attachments and ordered shape bodies |

Join the group after driver and emit as in the [plan](../PLAN.md).
Stage namespace_rows.lsrk with shared.lsrk. Prepend the row import in
oracle/extended.py and join the files named in order and extensions.
The stand-alone build also selects helpers from emit and syntax.
All integer IDs and offsets are u32. Absent IDs are 0xffffffff.
Writer results use the plan's i64 convention. A failed attempt publishes
nothing. The caller discards the output loan or retries with more space.

The first benchmark is editor element projection from authored attributes,
including JSON emission. Compare exact output before timing, alternate
optimized builds, retain raw samples and a Rust repeat as a noise control.
Use the median paired change and order statistics. A tie cannot justify adoption.

## What runs

`./check.sh` runs the differential gate, then stages a disposable copy
of Contract. It runs the stock suite, records private inputs and Rust
answers in a separate capture build, replaces the projected bodies with
the live adapter, and runs the focused and full suites. The full command
includes exact-agent-mcp. The gate compares process exits and the full set of
named test outcomes against stock. Matching failures pass the comparison
but still fail the full command. Every failed assertion remains in the
logs, and the partial adapter cannot earn rung 3. The test executables come from an
indexed scratch copy. Reuse requires the same pinned tree plus clean
tracked sources after restoring the files the adapter changed.

`./check.sh vectors` runs the differential, mutation and generated-input
checks without rebuilding the integration workspace. It writes vectors.json
under the scratch work directory. `./check.sh bench` prints the raw samples
and writes bench.json. These modes leave the full evidence file intact.

The projection ABI takes a borrowed byte packet and an independent output
loan. The adapter packs little-endian words followed by length-prefixed
UTF-8, byte or nested payloads. The graph header contains a name ID, four
counts and an element packet ID. Each definition has kind, name, component,
owner, type and file IDs, four span coordinates, then an optional write count
and its names. Edges carry target ordinal, file ID and span. Shapes carry
alias, file, name and body IDs. Errors are rendered by the diagnostic
producer. The sequence in oracle/adapter/graph.rs defines field order.
The writer handles each definition once and owns the temporary remapping
arena. Empty success differs from a negative refusal.

Rust retains the loader, the typed AST, the declaration and lexical walks,
the local scope lifetime, type discovery and the lifetime of the source and diagnostic tables.
It also supplies a temporary array of unfiltered authored element inputs.
K owns which elements and attributes survive, the spelling and span JSON,
selected reference ordinals, shape emission, alias allocation, parameter
formatting, action candidate choice and the recovery predicates.
The live namespace lookup lends K a flat declaration list. The shared
CliSymbolBinding rows belong to K for the duration of a lookup. K
selects or rejects ambiguous targets, preserves every matching ID
and selects the last local. Shape publication takes unsorted borrowed
bodies. K checks membership and orders the surviving ordinals.
K formats hint text and compares two checker results for the next retry.
Rust applies that decision to the syntax tree and invokes the checker. Ordinary
and editor exports here consume the resolved loan. The two path entry points
and the session entry still originate in Rust.

## Oracle and dependencies

The original 508 fixed cases include ten direct editor checks, 401 distinct captured
calls and 97 additional boundary cases. Temporary fixture roots and process
IDs are relocated in both the packets and expected text. The batch for
visible_fields preserves each reached source and its test name. Rust tests
are unchanged. The generated comparison uses the pinned private methods
where possible and an equivalent ordinal maximum for declaration selection.
It compares typed producer inputs. Malformed transport is covered separately.

The added 295 fixed comparisons cover CLI options, namespace lookup,
message text, shape order and declaration retries. The named test index
maps each symbols test to the original capture rows and each CLI call.
The argument observer forwards exec to the captured Cargo binary. The
K option decoder is a local test dependency while command is absent.
Tests still use the Rust frontend and its actual help and usage text.
The five small programs under repro/ check the unavailable dependencies.

For each byte writer in the generated binding, the control runner builds
a separate executable from the live projection path. Normal output must
equal the original Rust answer. Then a one-byte binding change must
reach the caller. Two seeded paths return the saved Rust answer, either
skipping the call or ignoring its result. Each must fail this check.
These are adapter-boundary tests. The full Cargo builds use ordinary
bindings and unchanged tests.

The Rust harness has 747 lines across oracle/*.rs. The build-copy adapter
and observer have 466 Rust lines in oracle/adapter/*.rs plus 214 Python
lines for installation and hook placement. These are scaffolding. The
vendored base files match snapshot 007. The syntax dependencies are
unchanged copies of scope/names and tree/spelling. oracle/join.py selects
the functions used here and the emit group's parameter validator.
