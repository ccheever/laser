# Planar physics audit response

The review concerned the earlier scalar solver and its harness. The
[ledger](coverage.csv) now marks all 15 implementation files partial.
[Evidence](evidence.json) records the compiler and reference identities
from the run. The reviewer's scratch directory was unavailable here.
I recreated the reported inputs from the descriptions in the audit.

## 1. Signed zero

I added the subnormal, two-body solve, the direct second-component
normal solve and the capture tie to [the Rust probe](oracle/row_audit.rs).
The initial regression set and four transport cases produced 20 wrong
answers before the fixes, including finite signed-zero differences.
The unilateral floor now returns positive zero on equality. Capture
takes the right operand on equal ordered values, preserving its sign.
The oracle compares every non-NaN float by its bits.

## 2. NaN and infinity

A joint's unordered scalar quotient takes the negative infinity lower
bound. Capture keeps a numeric minimum when one operand is unordered.
Warm start, joint bias and bounce now follow Rust's actual predicates.
Each position length gets its own lower bound before computing the
spacing for bounce, so an unordered position cannot hide a larger
finite position. A separate test caught that last error after the first
correction.

Run `./check.sh differential`. The committed cases run on the three
native test builds, wasm and the C interface. A further generated matrix
compares the optimized native interface with the pinned Rust methods
over 26,364 normal solves, 4,394 captures and 20,592 row updates. It
produced 4,036 differences before the fixes and zero afterward. This
matrix is a supplement to the fixed cases. It does not run on wasm.
NaNs compare equal regardless of payload. A NaN versus a number fails.

## 3. Accepted mutations

The near-singular normal cases vary the off-diagonal term around
0.999997 and the fallback threshold. Friction cases set both inverse
masses and inertias to zero and vary tangential velocity. The two
faults from the review are now permanent [seeds](oracle/mutations.tsv).
The test for each requires changed output on a Rust vector. A build
error cannot satisfy it. The native `./check.sh audit` uses the same
committed cases and four malformed buffer descriptors.

I ran all eight reviewed edits separately through the native audit.
Each exited 1 on values. In review order the mismatch counts were
8, 7, 4, 10, 16, 24, 3 and 2. For guards rewritten to handle NaN,
the mutant moves the same equality boundary in the new expression.

The first fresh kmutate sample also accepted two new changes. For the
fallback comparison, 3 times 0.7 rounds below 0.3 times 7, while 0.3
times the rounded result of 7 divided by 3 equals 0.7. The first
one-axis solution must win on that tie. Two mid-step refresh cases
check that the initial touching bit survives even when a fresh start
would choose the opposite value. The respective mutations now cause
one and two mismatches. All ten edits are permanent seeds.

The repeated scalar sample refused all 40 edits. Across 19 files,
107 of 108 sampled changes were refused. The remaining comparison
in CCD search is equivalent even for opposite zero signs. See the
[operand and output argument](mutation-survivors.tsv).

## 4. Evidence loss

The differential stage now writes differential.json and verified.json
under P2_SCRATCH. The report stage checks the compiler, reference,
joined program, snapshots and vector identities before assembling the
full tracked evidence. I compared the SHA-256 of evidence.json before
and after a successful differential run. It was unchanged.

## 5. Missing files

The ledger includes Cargo.toml, tests/earlier_rows.txt and all five
tests/main-durable inputs at rung 0. The report reads the pinned tree
and checks uniqueness, filenames, line counts and K paths. There are
75 Rust files and seven other files. Rust and Cargo read the fixtures
and manifest. The K code receives typed values or numeric buffers.
Rust owns saved-data decoding and the shape codecs.

## 6. Trace coverage

The previous trace recorded Rust bindings only. The separate diagnostic
build now also records successful returns inside the generated functions.
For each case, every successful binding must have a corresponding K
return. The trace requires every exported planar operation to run.
It changes only scratch compiler output. Ordinary Cargo results remain
separate. The [case log](oracle/calls.jsonl) gives the successful K
operations per test and the evidence separates direct calls from
operations reached only inside K.

The trace observed successful K returns in 249 of 279 cases. The 65
directly observed entries and the nine reached only inside K cover
all 74 exports. The nested calls were apply, query_point, record_contact,
refresh, response, solve, speed, warm and wide_bytes. The two failing
cases were the saved-world fixture and the ignored clamp control.

## Scope

The adapter still stores the row and body arrays, gathers and scatters
endpoint state and computes the second-point flag for the standalone
refresh helper. K owns the scalar transitions. The coverage row remains
partial. The engine lacks K owners for the full live world, retained
buffers and contact-world queries. A trace hit establishes execution
only. No file receives rung 3 credit.

## Reproduction result

The final differential on 9d7587d8 passed 2,269 Rust cases, 51,350
additional native cases, four buffer checks, 74 skipped-entry controls
and 117 seeded faults. The published evidence includes the failures.
The report exits 1. Both stock and adapted tests fail the saved-world
reserved flag assertion. Both also fail the ignored expected panic and
the chain-end and warm-start controls. Six unconfigured sweep tests
require SWEEP_CASES. All 66 configured runs pass. The 20 Wharf tests
pass. All 16 paired groups agree on case results and assertion details.
