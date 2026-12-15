# Response to the two leaf reviews

Both reviews assigned the implementation partial status at rung 2. They
confirmed replay of layout/api/tests/leaf.rs at rung 3. The implementation
row was lowered in a66e6fb82 while the following issues were open.

## A01, A02, A03, A34 and E22

Later finding 1 and earlier finding 2 concern the coupled minimum in
layout/api/src/leaf.rs. The Rust observer recorded the cases before the
fix. Replaying those words on the old K produced the following raw sizes.

| Input | Rust | Old K |
|---|---|---|
| A01, zero then auto | −9600, −9600 | 0, −9600 |
| A02, negative and positive zero | −9600, −9600 | 0, 0 |
| A03, auto then zero | −9600, −9600 | −9600, 0 |
| A34, two zeroes and fixed inline 640 | 640, −9600 | 640, 0 |
| E22, smaller negative borders | −150, −150 | 0, −150 |

The codec transports the original minimum's pixel bits. K masks the sign
and assigns LA_LEAF_ZERO_PX only to literal zeroes. When both minima are
auto or literal zero, la_leaf_plan starts both content minima at zero.
Otherwise la_leaf_bounds resolves the two lower bounds normally. Cases
74 through 84 in oracle/extra.rs include the controls, tiny signed lengths
and a percentage resolving to zero. The checked mutations disable the
paired rule, loosen it to either axis and change the sign or magnitude test.

## E29 and the retention limit

Later finding 4 and earlier finding 1 describe a panic on a valid usize.
The Rust test saved a real Rc and cleared it with thresholds through
usize::MAX. Before the fix the K replay failed private check 102 at
2^32. It also failed check 38 because an irrelevant threshold preempted
the request for a larger links slice.

K now widens the undo capacity to compare it with the original threshold.
The adapter lends the actual saved-vector capacity. The shared boundary
test checks release counts, empty retirement and reuse. The private K
test checks the retained capacity decision at equality, u32::MAX, 2^32
and u64::MAX and checks release just below equality. A seeded mutation
restores the erroneous refusal. A separate growth helper exercises the
last representable undo length and overflow without a huge allocation.

## Accepted mutations

Later finding 2 and earlier finding 3 are covered by compiled changes
in oracle/leaf_mutations.py. Each must produce a mismatch on the Wasm
replay. A compiler failure cannot satisfy this check.

| Fault | Regression |
|---|---|
| N1, wrapping the four edge terms | Huge four-sided borders, large padding with i32::MIN sides, a maximum gutter and a block with 255 em dimensions |
| N5, wrapping the used size | The same extreme edges plus maximum height with a top border |
| N3, dropping the intrinsic guard | Private checks 104 and 105 compare the first host request with the same positioned definite offer in intrinsic and layout mode |
| M5, treating stretch as intrinsic | Size, minimum and maximum stretch under a min-content offer with a second lookup in the same memo |
| M6, wrapping the baseline | A baseline ten units below i32::MAX, 100 px padding and a 6400-unit top border |
| M8, losing the ratio round trip | Intrinsic percentage width and minimum with a 3 to 7 authored ratio, no natural size and maximum contribution 101 |

## Rung 3 bypass

Later finding 3 and earlier finding 4 describe a Rust-only replacement
passing the suites. The check instruments a scratch copy of the emitted
native K entry points. Each Cargo suite has a new trace. The API tests
must enter the solver, measurement and post paths. Flex must query the
replacement tag. The boundary checks must use the public cache. Together
the suites must visit all seven exported adapter functions and all eight
dispatch operations the adapter calls. Restoring the Rust original must
pass the unmodified leaf fixtures and fail the same execution check.

## Dependencies and scope

The leaf group has no vendored base files. The earlier standalone join
used tree's stale text provider. The join now reads the newest published
text source once and compares the six other joined base files against
the same snapshot. The shared layout API still owns its other services.
The adapter retains opaque callback objects, invokes host callbacks,
grows the loans K requests and applies K's effects to the tree and arena.
No text parser, platform transcendental, serde implementation or duplicate
coverage claim was identified in either review.

## Earlier finding 5 and the later Lean recount

The counts include the sibling implementations in the join. The new
evidence records the SHA-256 of that source alongside the Lean counts
for both targets. The compiler pin comes from the environment, and
rustc reports its version in the reference workspace. Regenerate the
evidence when any joined provider or the compiler changes.
