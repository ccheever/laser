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
The new compiler continues to reject the nested URL probe below.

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

## routing.rs, 883 lines held at partial

Publication must consume K visit rows with URL spans directly.
The unmodified publication.rs:345,450 and publish.rs:221,283 require
Rust Rows<Entry> and BTreeSet<u64> by reference. The numeric row is
shared across K files. A direct loan of the nested URL cannot be used.

```
$ laser check repro/publication.lsrk
repro/publication.lsrk: K line 4: public record fields require a fixed-width integer, float, bool or shared record
```

K returns an origin index and owns the ordered visit map, inspector
changes and pushed bits. The Rust publication mirror still materializes
the strings and typed containers. A shared consumer of the same view
would remove the mirror without changing the compiler. See NOTES.md
for the exact lead request. The session, journal and queue are external
engine services. The line count is the file affected, not unported LOC.

## Crate inventory at e8e8008207

The merged lead checker stops before completing the crate totals.

```
$ python3 -B oracle/inventory.py
AssertionError: engine/core-engine/src/routing_tests/local_drag.rs
```

The fixed inventory records src and input/coverage.csv records test.
Both files belong to other writers. The six rows of this group pass
the same aggregate function in isolation. This affects the merged
inventory only. See the request in NOTES.md.
