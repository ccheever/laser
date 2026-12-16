# Leaf audit response

## Review of 549c1a092f

The reviewer confirmed both rung 3 rows. All 422 observations from
42 additional cases matched Rust. The three gaps concerned the full
join and six mutations that escaped the earlier tests. The production
files and coverage claims remain unchanged.

### Gap 1, full join

The audit on 91ed8193 stopped at the Lean cutpoint in la_child_prefix
after lists changed. The full check at 4136904fc3 uses the integrated
providers from e8e8008207 and the compiler selected by the environment.
It still includes all of lists and enforces certification. The six joined
base files match snapshot 007, which also supplies the text validator.
There is no leaf-owned vendored base copy.

### Gap 2, hidden overflow

Case 106 in oracle/extra.rs reproduces the reviewer's case 29. Both axes
are Hidden, the left and top gutters are −50 raw, the space is default
and the host returns 3200 by 3200. The scroll service floors the negative
gutters to zero. The leaf still has to publish a scroll container.
Removing Hidden in N5 changes word 8 from 1 to 0. Cases 107 to 111
check Hidden independently on either axis and compare with Clip,
Visible, Auto and Scroll.

### Gap 3, remaining mutations

| Change | Check and observation |
|---|---|
| N2, omit the cyclic minimum floor | Private check 119 passes −1, 0 and 1 to the content-box bounds calculation and expects 0, 0 and 1. Rust cases 121 to 124 also exercise cyclic minima. |
| N3, omit the ratio transfer floor | Checks 120 and 121 use a one-to-one authored ratio in both directions. The same three signed inputs exercise the intermediate floor before a final size can hide it. |
| N6, default missing width to one | Cases 112 to 116 use a ratio-only replaced leaf, 1 to 4 ratio, zero host size and a block min-content minimum. At an indefinite offer Rust finishes at zero. The mutation asks the host to measure again. Definite zero, definite one and fixed one exercise the alternatives. |
| N10, raise the slot limit by one | A synthetic header points to free slot zero in a six-word loan. Check 117 rejects high water 0xfffffffd and 118 verifies no edits. Checks 86 and 87 accept 0xfffffffc and reuse that same slot. A free slot prevents the candidate-index limit from masking the fault. |
| N12, treat a fixed non-auto size as stretch | Cases 117 to 120 use positioned fixed axes of 100 and 300 raw with an authored one-to-one ratio. Each axis is tested with Auto and 2 px. Reapplying the keyword minimum to the explicit size changes a completed response to a new host request. |

All six substitutions are permanent cases in oracle/leaf_mutations.py.
Each must build and produce an observable mismatch on the Wasm replay.
Negative intermediate results are tested directly in K because ordinary
host validation can reject a negative size before it reaches the floor.

### Mutation sweep records

Each run used seed 2 and a passing unchanged control. The sizing and
table runs were repeated for the new boundary tests. No other production
file changed. The previous sweep records for the other three files are
retained under the compiler that ran them.

| File | Compiler | Refused | Equivalent | Timeouts |
|---|---|---:|---:|---:|
| sizing.lsrk | 3214567e | 38 | 2 | 0 |
| table.lsrk | 3214567e | 40 | 0 | 0 |
| frame.lsrk | 91ed8193 | 40 | 0 | 0 |
| memo.lsrk | 91ed8193 | 39 | 1 | 0 |
| metrics.lsrk | 91ed8193 | 39 | 1 | 0 |

The sizing command exited 1 for the two expected survivors. The
[equivalence notes](mutation-survivors.tsv) cover each one. The first
chooses between equal operands, and the second changes a field before
its unconditional assignment. The signed floors, hidden overflow,
keyword decisions and high-water guard have separate compiled mutations
in the default check.

### Current verification

The clean run used compiler `3214567e49a7c269f30b969994aa3e2fde1541a2`
and rustc 1.100.1. The environment had advanced past the 335a4d45
pin mentioned in the review. The [evidence](evidence.json) includes
the observed compiler, host, joined source and vector hashes. The
Update 7 driver checks the single generated file path and requires a
complete entry, zero entry errors, every expected test name and a pass
for each test. It records the basename of the generated file. Applying
that change to the complete report preserved all other fields exactly.

- The full check ran from a clean archive outside the checkout. The
  leaf directory stayed unchanged. The Rust-free build produced the
  same joined source. Native64 and wasm32 each had 4,315 of 7,597
  sites approved by Lean and 3,282 residual checks.
- The Rust observer passed 71 tests and recorded 1,689 calls, including
  all 12 fixtures. Its 1,038 distinct observations plus 316 generated
  vectors matched on Wasm and all three native test modes. All 47 K
  tests passed. All 100 selected faults compiled and produced a mismatch.
- The integrated API, flex and boundary suites passed 112, 67 and 9
  tests respectively. The Rust-only control passed all 12 fixtures and
  the witness rejected it for making zero visits to K.

## Earlier two reviews

Both earlier reviews assigned the implementation partial status at rung 2. They
confirmed replay of layout/api/tests/leaf.rs at rung 3. The implementation
row was lowered in a66e6fb82 while the following issues were open.

### A01, A02, A03, A34 and E22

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

### E29 and the retention limit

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

### Accepted mutations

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

### Rung 3 bypass

Later finding 3 and earlier finding 4 describe a Rust-only replacement
passing the suites. The check instruments a scratch copy of the emitted
native K entry points. Each Cargo suite has a new trace. The API tests
must enter the solver, measurement and post paths. Flex must query the
replacement tag. The boundary checks must use the public cache. Together
the suites must visit all seven exported adapter functions and all eight
dispatch operations the adapter calls. Restoring the Rust original must
pass the unmodified leaf fixtures and fail the same execution check.

### Dependencies and scope

The leaf group has no vendored base files. The earlier standalone join
used tree's stale text provider. The join now reads the newest published
text source once and compares the six other joined base files against
the same snapshot. The shared layout API still owns its other services.
The adapter retains opaque callback objects, invokes host callbacks,
grows the loans K requests and applies K's effects to the tree and arena.
No text parser, platform transcendental, serde implementation or duplicate
coverage claim was identified in either review.

### Earlier finding 5 and the later Lean recount

The counts include the sibling implementations in the join. The new
evidence records the SHA-256 of that source alongside the Lean counts
for both targets. The compiler pin comes from the environment, and
rustc reports its version in the reference workspace. Regenerate the
evidence when any joined provider or the compiler changes.

### Generated mutations

The command in README.md ran on all five implementation files with
seed 2 on compiler 91ed8193ec878057442a32463ff2c33e4a7b57be. Each unchanged copy had to pass before testing the changes.
After adding tests I repeated the campaign on the clean archive at
9c5d9f779. The storage change moved the overflow guard into a helper,
so the two samples for table.lsrk can differ. The permanent selected
changes include the dropped guard in that helper.

| File | Initially survived | Clean repeat rejected | Clean repeat survived |
|---|---:|---:|---:|
| metrics.lsrk | 1 | 39 | 1 |
| memo.lsrk | 2 | 39 | 1 |
| table.lsrk | 1 | 40 | 0 |
| sizing.lsrk | 8 | 38 | 2 |
| frame.lsrk | 2 | 40 | 0 |

No trial timed out. The [four remaining changes](mutation-survivors.tsv)
preserve results. The new tests distinguish a rejected mismatched memo
width, a missing success bit on a block offer, the block-text refusal,
the absent fixed-inline flags, both fit-content limits, the positioned
ratio condition, the border ratio selection and the replaced-only
keyword pass. The gate builds and rejects each of those changes.

### Verification at 5aa6dae10

The previous full command ran outside a clean archive of 9c5d9f779 with fresh
target and Laser cache directories. The files under leaf were unchanged.
The Rust-free build used a separate archive with the API and base snapshot
006 only. Both builds produced byte-identical joined K.

- Native64 and wasm32 each had 4,225 of 7,317 sites approved by Lean and
  3,092 residual checks.
- The Rust observer passed 71 tests. Its 1,484 calls included all 12
  original leaf fixtures. The 914 distinct observations and 316 generated
  vectors matched on all three native test modes and Wasm.
- All 42 K tests and 94 selected mutation checks passed.
- The API passed 112 tests, flex passed 67 and the adapter passed nine
  boundary tests. The original Rust control passed the 12 leaf tests
  and failed the execution check with zero visits as required.

The previous evidence at 5aa6dae10 recorded 94 mutation mismatches. [Coverage](coverage.csv) records the source complete and the test
replayed, both at rung 3. The subsequent review confirmed both rows.
