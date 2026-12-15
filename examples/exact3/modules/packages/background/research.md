# Background study

## Registration

[observed] The first 24 vectors matched on all three arms. Accepting only
intervals strictly greater than the lower bound failed two cases. Lean approved
78 sites and left 44 checked, including the unchanged base 003 text and radix
providers. K owns trimming and message construction in a caller loan. A test
reader initially split a UTF-8 NEL inside a JSON string. Splitting on LF
preserves it. A second scratch copy collided with existing symlinks, so checks
now recreate the isolated tree.

## Redirects, declaration and L1

[observed] After the first slice, 34 redirect rows and one full schema matched.
The declaration is constant data in K, captured once in wire order and checked
against the original constructor. The K redirect grammar uses gr_lower,
gr_digit and comparisons from grants. The Rust constructor folds ASCII only.
The grants URL parser would also rewrite hosts, so bg_hop keeps the package
grammar. The vendored door and schema snapshots describe the external owners.
Their incomplete K implementations cannot operate on a caller's live Rust
ModuleDoor. The package treats that object as a borrowed effect provider.

[observed] Adding the reducer brought replay to 107 vectors. K edits ordered
objects and emits the durable intent or reply as part of the new revision.
wire.lsrk visits compact, typed JSON projections, retaining untouched spans
and comparing escaped keys in decoded order. The base 003 JSON renderer
does not retain spans. The port uses its sibling number, radix and text
routines for integer, escape and UTF-8 operations. ReducerInput, ReducerState
and ReducerEffect use the doubles wire layout. No doubles K existed in the
checkout. The standalone reducer takes the environment as implicit because
the reference never reads it.

## Native schedules

[observed] The default budget and seven multi-step traces brought replay to
115 tests. The budget calculation uses the whole-item quotient except when
the limit is u64::MAX, for which a saturated elapsed time always fits.
Completion wins over expiration, which wins over a simultaneous budget stop.
History is appended once after a successful wake. The host checks the size
returned with each revision. This follows the reserve-before-publication
discipline in directory and layout_graph with caller storage for wasm32.

## Door and dependencies

[observed] The door supplies admission, delivery, cancellation and grant
queries to a K continuation loop. The session stores pending calls by
request ID. Removal precedes execution. Additional deliveries join the tail
of the work list. Teardown cancels in numeric order and filters stale wakes
after all releases. Rust owns the live external service and borrowed type
projections. The adapter invokes K for each transition. Its only durable
representation of the package's session is the K snapshot.

[observed] At integration tree e1c90be6, vendor contains unchanged K files
from grants, door, schema and doubles. Only grants/text and the four base
004 files in order are linked into the background module. The other copies
document the dependency interfaces. The published doubles port keeps the
typed reducer with its caller. No other crate's scheduler or grant policy is
duplicated here. The local helpers in wire.lsrk exist for compact JSON
subtree spans, sorted key splicing and escaped key order. Base 004 ignore
needs a stack per nesting level and accepts whitespace. The compact scanner
borrows already typed tokens and tracks only depth. A joined build lets K
helpers remain private and shares the record declarations from base/fields.
There are no additional shared record types in this package. The updated
compiler accepts the complete joined module.

## Evidence and limitations

[observed] The Rust harness runs the test scenarios against the pinned crate.
A second real door supplies the corresponding completions in the queue
fixtures. The replay checks the requested operations in order and compares
terminal results, active keys, resumed replies and wake histories. It also
checks the entire serialized schema and both halves of reducer state with
every effect. A second example observes str searches in a copy of the
platform source test, including the seeded Swift and Kotlin changes. K
replays all 288 byte searches. The original test files remain byte-identical
for the integrated run. The ignored macOS probes require Xcode. Neither
source searches nor hostless receipt tests demonstrate OS scheduling.

[observed] [Mutations](oracle/mutations.py) clone only the path from one
test to the modified function, naming each clone independently. The
unmodified graph passes first. An early mutation dropped the colon guard
after a bracketed host and survived the input ending in `[x]foo`. The
digit check still rejected that suffix. Adding `[x]x443` isolated the
missing separator. Compilation errors cannot satisfy the mutation check.
Some invalid range mutations trap, which is also a detectable difference.
The proof checks bounds and effects under entry assumptions. It cannot
establish intended JSON contents or runtime behavior of the foreign caller.

[observed] The port copies state on updates and scans maps linearly.
Large histories and repeated FIFO reserialization may be expensive.
Memory refusal is tested on an explicit loan. Allocator failure and a
caller unwinding during a door operation have no equivalence evidence.
Typed Rust input and output conversion, the generated FFI and backing
storage remain integration costs. An unexpected K trap has no known
partial charge. No test covers documents beyond the u32 slice limit.

## Registration baseline

[observed] The final [seven pairs](oracle/baseline.json) ran 500,000
validations per arm with alternating order after warmup. Each process
checked all five results first and observed 18,100,000 message bytes in
the timed loop. Median times were 44.06 ms for optimized Rust and
41.74 ms for K including the ABI and String conversion. The paired changes
ranged from −16.39% to +8.84%. Both median peak process sizes were
2,384 KiB. This is whole-process RSS, including the two implementations
in one executable. The K validator uses a 96-byte output loan and a
20-byte digit buffer. The benchmark includes no scheduler, reducer or OS
work. Shared machine noise and seven samples preclude a parity claim.

## Independent fault sample

[observed] kmutate with seed 1 tried ten changes per file except for
schema.lsrk, where it found only one numeric initializer. The runner checks
wasm32 against the committed oracle and private tests. It sampled 61 edits
in total and accepted five on the first pass. It does not classify compile
errors separately. The targeted three-arm tests check the declaration
strings and other changes that this sample missed.

[observed] One accepted edit changed the comma test in bg_after from
`and` to `or`. In the previous cases the next caller stopped anyway on
a non-key or the end of an array. A nested array now checks that the
last child returns the missing-position sentinel. Another edit removed
the short-key guard from bg_step. The Rust ABI supplies valid quoted
strings, so a private test truncates the wire after the opening quote.
With the guard removed the subtraction traps. Both edits now have
dedicated three-arm mutation witnesses. The three remaining equivalent
changes are explained in [mutation-survivors.tsv](mutation-survivors.tsv).
The two flags on the same decimal formatting line were disambiguated by
changing the radix flag separately. That changed a remaining count from
16 to 10, while changing uppercase has no effect on decimal digits.

[observed] K record imports can now share scalar fields. They do not let
a caller pass its live ModuleDoor by reference. The explicit request
loop keeps the external effects visible. The projection of the Rust
package tests includes a source-only case. A separate Swift typecheck
inside the code generation test is gated on macOS. Any live Swift result
would need its own run on that platform.

## Reproduction results

[observed] A fresh-cache build of the joined K alone, with RUST_TREE
unset, compiled a native static library. The module had the same SHA-256
as the one checked in the integration run. Lean approved 980 of 1,328
check sites, leaving 348 runtime checks. The standalone wasm32 build
reported the same counts.

[observed] The replay had 135 Rust-derived vectors, including 339 commands
in 21 stateful traces, and 11 private K cases. All 146 passed in optimized
native, forced-check sanitizer and Pilot builds. The 288 source searches
bring the total to 434 per build. Node replayed all 135 production vectors
on wasm32. Integration with the adapter passed all nine Linux background
tests and 41 registry tests. The registry marked 23 other tests ignored.

[observed] Repeating the same ten automatic faults each on wire.lsrk and
reducer.lsrk rejected all twenty. Across the seven implementation files
the [final sample](oracle/automatic.tsv) rejected 58 of 61, with three
equivalent changes and zero timeouts. This sample and the targeted
mutations overlap and should be counted separately.

[observed] The final six batches each rejected all sixteen targeted
changes. The harness required all 96 distinct failing test IDs. The
unaltered tests passed first. A diagnostic alone cannot meet that check.
