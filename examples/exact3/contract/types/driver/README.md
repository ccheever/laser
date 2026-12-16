# Contract type driver

The driver closes the crate graph. Scope queries borrow the frame
indices, one first-match row per frame. K selects the innermost
match, rebases item, index and bound references across region frames
and preserves other local indices. Ordered write records carry all
four span coordinates and the local id. The latest matching write
wins even if its id is the largest u32. K also filters generated
names and actions before the syntax suggestion service runs.

A branch retains a reference to its immutable component label and
its borrowed frame handles. Push and pop requests publish K's frame
kind and length. Adding a name selects the mutable frame, where the
frame service copies shared payloads before publication. Callers
retain result handles through the check and release them together.

[The test ledger](oracle/test-replay.json) records all 29 scope
tests and the three page cases. The driver and joined gates check
file bytes and each outcome against the unmodified Cargo run.
The parent joined run also installs [component_scope.rs](../oracle/component_scope.rs)
in place of the checker's declaration-frame builder. The K directory
assigns reference kinds, indices, synthetic bindings and the original
declaration type IDs. The adapter projects rows into the mixed
checker's frame. The standalone driver run covers the earlier
scope and stack operations. Shape construction, expansion and
general expression inference still require Rust.

Run `./check.sh bench` for a cloned branch with outer and inner
writes, local and region lookups and an action. The same invocation
compares a full component check with the two K driver operations
installed. Both workloads include a second stock arm for noise
and a separate allocation pass.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 216 |
| Rust projections | 63 |
| Rust adapter | 165 |
| Rust benchmarks | 77 |
| Python | 431 |
| K private probes | 10 |
| Shell | 24 |

## Joined driver

The parent [installer](../oracle/combined.py) also bypasses
`check_with_sites`, `check_declarations`, the type predicates,
`source_argument`, `fits`, `ascribe` and `record_source`. K controls
the service and declaration order, retains the first action and
runner signatures, selects the next argument to unify and refuses
a signature change before updating its stored result. The joined
inference path uses K for literals, name resolution, members,
operators, branch checks and diagnostic bytes. The four-word
frame entries carry the borrowed spelling offsets for declarations.
All these probes run in the parent gate. The independent group gate
continues to exercise the scope and stack replacements separately.
The driver remains partial for the object, recursion and upstream
service dependencies in [NEEDS.md](../NEEDS.md).
