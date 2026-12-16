# Routes

## Friction

The first grouped edit signature used `edit index, outlets, nodes: Slice[u32]`.
Laser reported LSR1003 on the last two writes. Each destination now has
its own edit and type. A group-wide mode or a direct diagnostic at the
signature would have made the mistake easier to find.

Adding no-router and bar observations initially produced a positional
call such as `ce_routes_projection(true, false, false)`. The compiler
reported `[LSR0108] call to ce_routes_projection requires named arguments`.
The generator now emits `ce_routes_projection(linked: true, session_route: false, spelled: false)`.
It would help to have a suggested replacement showing all parameter
labels in one diagnostic. These were authoring errors. Neither requires
a compiler change to proceed.

The compiler rejected an editable record slice passed to a read-only
helper (LSR0105, SlabView). ce_routes_lower now borrows edit rows as
well. Local fixed record arrays did not support as_mut_slice (LSR0107).
The native oracle lends generated CeRoutesVisit rows instead. Update 7
now supports fixed numeric row arrays up to 4,096 padded bytes. The
variable-size production visit and reader arrays still use caller loans.
The compiler still rejects a nested URL slice in repro/publication.lsrk.
The shared span loan now removes that requirement. The fixed-array
test uses a separate two-record short output. Chaining take_mut on
a writable record array produced LSR0107. A writable prefix view
would allow the test to reuse a larger output.

A shifted status had to be written `(step>>32)!=0` (LSR0010).
Listing the two conflicting operators would help. The decimal loop
uses `value=value/10` because `value/=10` produced `invalid assignment
target`. An operator-specific diagnostic would have identified the unsupported assignment.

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

## Shared join at 03cc742837

The routes, state and windows join passes with 72 inputs, 9,664
lines and zero diagnostics. The all-group assembler reports a
cross-group name collision before checking the source.

```
ValueError: CeProjection declared in types.lsrk and snapshot/mount.lsrk
```

The first declaration is a record. The second is the snapshot group's
owner. The lead has the exact request in NOTES.md. The merged inventory
now accepts the local_drag.rs classification and validates all six
assigned paths.

## Service ownership

The visit rows, inspector, pushed flags, fence accessors, cache and
dialog flight all use the shared declarations. The shared span API
removes the previous 883-line publication blocker. The lead's combined
Rust bridge must run route_consumers after installing the transforms.

The call to record in routing.rs transfers a cause, verdict and writes
to the engine. ce_turn_append accepts an already allocated API turn
handle. Only lib.rs and journal.rs can supply that handle and its
numbering. The dialog reader borrows the last projection's entry
numbers. ce_projection_active checks a live descriptor but does not
resolve visit IDs to nodes and outlets. Neither external store belongs
to these three source files. NOTES.md records both requested interfaces.

## Scale and check duration

The reverse-order benchmark in AUDIT-RESPONSE.md records quadratic
selector and mount costs. The 100,000-slot case matched BTreeSet
but took 5.94 seconds in K. The route and canonical providers use
u32-addressed graphs. Display can cross a slice boundary in pieces.
A graph or whole provider input that exceeds one u32 extent requires
a segmented provider interface. The growth tests exercise the
arithmetic near u32::MAX. No multi-gigabyte scene was built.

The reviewer stopped during integration after more than 40 minutes.
K fault trials now overlap the stock Rust comparisons. The full
command keeps the portable, native, development, dependent and
negative-control builds. The clean rerun took 28 min 21 s on the shared machine.
