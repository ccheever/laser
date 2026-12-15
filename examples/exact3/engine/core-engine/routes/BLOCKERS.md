# Routes

## Friction

The first grouped edit signature used `edit index, outlets, nodes: Slice[u32]`.
Laser reported LSR1003 on the last two writes. Each destination now has
its own edit and type. A group-wide mode or a direct diagnostic at the
signature would have made the mistake easier to find.

## Rung 3 for all six paths

Both the clean scratch copy of the pin and the adapted engine reproduce
this failure with Rust 1.100.1. Run
`cargo test --offline --locked -p exact-core-engine --test contract`.

```
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

The generated fixture belongs to core-link. The pin and fixture stay
unchanged. The full command remains in check.sh. A separate command
runs the library and every integration target other than contract.

Adding no-router and bar observations initially produced a positional
call such as `ce_routes_projection(true, false, false)`. The compiler
reported `[LSR0108] call to ce_routes_projection requires named arguments`.
The generator now emits `ce_routes_projection(linked: true, session_route: false, spelled: false)`.
It would help to have a suggested replacement showing all parameter
labels in one diagnostic. These were authoring errors. Neither requires
a compiler change to proceed.

## Ownership and the integrated ABI

A body-free adapter still needs the shared engine's typed session,
scene-number, publication and queue services. Those files belong to
other groups. The group bridge still allocates typed Rust containers,
reads ancestor chains, transports route provider values through
serde_json, calls session and journal services and retains the native
flight. README.md lists the exact boundaries. Changing the shared engine
or the other groups to replace these services is outside this assignment.
All three production rows stay partial. There is no outstanding Laser
compiler failure.
