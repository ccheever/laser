# Planar physics audit response

## Fourth review

The independent reviewer confirmed the unedited Update 7 differential
on macOS arm64 at 31a620780c, with the Rust minimum probe selecting
the arm64 tie rule. All 2,586 native vectors, 15 alternate zero cases,
30 ABI boundary cases and 64,718 generated inputs agreed. The three
K builds and wasm passed 2,601 replays. The reviewer also confirmed
the bounce bypass refusal. This raises src/solver/row.rs to partial
at rung 2. The enclosing SolverScratch still belongs to Rust.
That arm64 run predates the additions below.

### R4-1. Segment coverage at zero

I reproduced m3 before changing hull.lsrk. Replacing the inclusive
second comparison with a strict one passed all 2,631 old audit cases.
The new [Rust probes](oracle/geometry.rs) place a vertical core behind
the horizontal segment, with a previous normal pointing up. They use
the four ghost directions in the review, both signs of zero and the
immediately adjacent floats around 0 and 1. Rust supplies the patch,
swept patch and direct covers answers. The ten distinct covers probes
also include unordered inputs.

The old strict mutant missed eight patch and eight sweep_patch answers,
including the two-point contact at x=0. Three direct covers answers
also differed, one on the independent unordered case below. The
[seeded suite](oracle/mutations.tsv) mutates both endpoint comparisons
and checks m3 through both patch operations. The ordinary audit also
checks the endpoints directly.

I found a concrete difference in the previously private covers helper.
With segment (0,0) to (1,0), a point at (+infinity,0) and infinite
radius, the first projected distance is infinity minus infinity. The
second is negative infinity. On the copied old helper K returned true
and the original Rust Hull::covers returned false. This is a direct
helper probe, with no claim that a valid scene reaches those inputs.
[The K code](hull.lsrk) now requires the first distance to be at most
zero, including Rust's rejection of NaN.

I also moved Hull::separating_axis into K. It enumerates both hulls'
edge normals and vertex-to-edge directions, computes both rounded
support distances and preserves the earlier direction on ties. All
192 new search vectors agreed with the private Rust method. The two
search passes have separate omission seeds. K now calls support and
closest inside this search. The trace checks these nested calls and
the direct search call in the same accelerating-press case. It also
requires a direct covers call in the held-trajectory sweep. Geometry
remains partial for shape storage, saved codecs, construction and the
binary64 support plane.

### R4-2. Tying the recorded sweep to its inputs

The old records could not establish their input identity. I invalidated
them and sampled all implementation files on 3214567e. The new
[driver](oracle/sampling.py) records SHA-256 hashes of the compiler
context, implementation files, joined source, vendored files, vectors,
comparison scripts and result rows. Each file points to the digest of
the common manifest and records its own source hash and sample limit.
A missing or changed input prevents reuse. The report recomputes the
keys even when reading results from a new checkout.

Each job has a private copy and build directory. kmutate runs at most
two jobs and 40 faults per file. The fast stage compares all recorded
calls that reach the mutated file, using only their K dependencies.
An accepted change must also survive the full native ABI comparison.
Both commands must first succeed on an unchanged copy. A timeout
cannot supply a valid record. The [equivalence notes](mutation-survivors.tsv)
describe each accepted change.

The 24 current samples rejected 179 of 182 changes, with three
equivalents and no timeouts. In a separate checkout I changed the
file, a shared record file, a vector file, the fast comparison
script, vendored physics-core math and the compiler pin one at a
time. Each edit invalidated reuse. Restoring the inputs validated all
24. The quick stage passed 2,889 cases. Seeding m3 alone on the
corrected implementation produced 18 mismatches.

### Controls and remaining scope

The [binding tests](oracle/controls.py) build independent Rust
monomorphizations for the real return and a substituted answer
for each of 82 generated bindings. The latter calls K, then discards
the result and returns a value from the fresh Rust harvest. The same
test checks both versions with and without a changed first result
field. All 82 ordinary checks passed and all 82 substitutions failed
on the changed answer. These controls share one Rust test executable.
They do not build 82 copies of the entire engine.

The integration build also verifies the actual [installed modules](oracle/installed.json)
against their reviewed call lists and content hashes. In a scratch
copy I removed the bounce_point_2d replacement. This failed the
installation check on solver/row.rs before Cargo. The trace remains
an independent runtime check. All 82 exports ran, 69 through direct
bindings and 13 through nested calls only. All 279 traced results
agreed with stock and 249 cases reached K.

The [optimized Rust probe](oracle/zeros.rs) compared all four ordered
pairs of signed zeros through both minimum and maximum. The lifetime
test first found that the fixed inputs fit the inline storage. Larger
inputs now force heap use. Across 64 calls each to pass, batch, sleep
and arrange, the native runtime allocated 320 blocks with two live
at peak and none outstanding. The storage test covers per-call K
arenas. Rust still holds World, the long-lived solver and pack buffers
and all saved-data codecs. There is no K parser claim or serde adapter.

The combined gate compares names, outcomes and assertion text with
the stock control. The full wide-scene report and timing differences
remain in evidence. The separate rung 3 field stays false on shared
failures. Individual test stages still return their own failure status.

## Third review

### R3-1. Signed zero in capture

I reproduced vector 1051 before changing the row. With the reviewer's
arm64 answer, the old native ABI returned 0x00000000 for approach where
0x80000000 was required. Replaying the three point captures, one row
update, two aliased windows and ten generated capture inputs with that
tie rule gave 16 differences on the previous implementation and zero
on the corrected one. The first point case is also in the matrix of
twelve sign and gap combinations. I included the eight signed-zero
solve probes for the other minimum site. They had no visible effect.

[Capture](solver/row.lsrk) now applies the target's zero rule in K.
AArch64 takes the union of the two zero sign bits. On x86-64 the
pinned Rust build selects the second operand. Other ordered inputs
and NaN handling still use the ordinary minimum path. Rust passes an
architecture flag through the binding. K propagates it through
record_contact, update and window. No Rust wrapper changes an answer.

Run `./check.sh differential` unedited on either system. The private
Rust probe checks the actual minimum in both orders and regenerates
native vectors. The [target fixtures](oracle/minimum.jsonl) key the
six alternate bit patterns by operation and arguments. The harness
selects the expected fixture before comparing with Rust. It never
normalizes a harvested zero. All three K builds and wasm run the
native vectors and the 15 opposite-convention probes. The generated
matrix also compares directly with the native Rust on each machine.

On Linux x86-64 with compiler 3214567e, 2,586 native vectors, 15
alternate cases, 30 ABI boundary calls and 64,718 generated
inputs agreed. All 2,601 replays passed on three builds and wasm.
The harness detected 80 skipped exports and rejected 174 named faults.
Both Lean targets approved 1,028 sites with 458 residual checks.
I also reran all 20 seeded faults that touch these four operations
with the arm64 fixtures first. The three builds rejected all 20.
The version 2 test report must contain the expected complete entry
and a passing status for each test.

I inspected optimized Rust output for x86-64 Linux and AArch64 Android
on this machine. The minimum lowers to minss and fminnm respectively.
The arm64 results above use the reviewer's expected bits on Linux.
A native macOS arm64 rerun is still needed to confirm the whole build,
including Cargo linking, so the [row](coverage.csv) stays partial at
rung 1 for this review.

### R3-2. The fast audit missed rolling resistance with a zero arm

I reproduced D by changing `src.arm>zero` to `src.arm>=zero`.
The old audit accepted all 2,593 comparisons. I added both signed
zero arm inputs corresponding to generated rows 51638 and 51639 to
[the pass corpus](oracle/pass.rs). Both inputs expose the changed
state in the mutated library. They run in the quick audit and the
full replay, and D is also in [the fault list](oracle/mutations.tsv).

### R3-3. Stale physics-core dependencies

I refreshed all 59 changed game files from 03cc742837, including
the joined physics/core/math.lsrk and physics/core/batches.lsrk.
[The manifest](oracle/game-source.json) checks the contents of all
324 copied files against that publication. The three libm sources and
license match snapshot 007.

### Trace and the integrated bypass

`./check.sh trace` builds its own Cargo test workspace. It checks
the original test bytes and obtains the executables from the selected
Cargo artifacts. The intermediate adapters also resolve their stock
executable and dependency search paths from Cargo, including proc
macro libraries. Neither stage needs a prepared stock target.

In a clean copy with an absent stock target, I removed only the
`row('capture_point_2d', ...)` replacement from oracle/adapter/solver.py.
All 107 active unit tests passed. K still executed capture in 42
cases, including the packed boundary test. No direct binding call
remained. The trace stopped on `missing direct K calls` for capture
in `solver::lanes::tests::planar_packs_at_the_boundaries_equal_the_scalar_rows`.
[The direct checks](oracle/direct.json) also require window and lane
in that case and 69 distinct direct entries across the traced suites.

Restoring the replacement collected 279 cases, with 249 reaching K
and all 80 operations observed. The trace still exited 1 for the
original earlier_rows assertion and the ignored clamp panic control.
The ordinary uninstrumented integration run matched all default Rust
outcomes and assertions, including the earlier_rows failure and 20
Wharf passes. No whole-crate rung 3 claim follows from these checks.

### Mutation and portability checks

I reran the reviewer's seven mutations individually on scratch copies.
The clean `./check.sh audit` compared 2,631 cases with no differences.
The same command refused every mutation by value.

| Mutation | Differences |
|---|---:|
| n2, missing zero-mass return | 8 |
| A, missing prescribed endpoint | 1 |
| B, missing same-body spin | 1 |
| C, missing shared-cell return | 4 |
| D, rolling on a zero arm | 2 |
| E, truncated tick mask | 1 |
| F, two-ulp bounce step | 6 |

The new sample also found `op==5` replaced by `true` in p2_update.
No Rust caller requests an operation above 5. I added an ABI test
that passes operation 6 with nonzero held impulses and requires the
original endpoint motion. The change now gives one difference. This
case is counted separately from the valid Rust calls.

I repeated the scalar row sample after adding that test. All 40
mutations were refused. The window and pass runs refused 21 of 22
and 12 of 12. The aggregate across 24 implementation files is 179
of 182, with three [equivalent changes](mutation-survivors.tsv)
and no timeouts. The other 21 files keep their previous results and
compiler pins in the evidence.

In a separate tree with RUST_TREE empty, `./check.sh build` produced
identical K, module graph and generated C and Rust bindings. The five
dependency probes passed and all three expected diagnostics reproduced.
Saved-data codecs and persistent solver storage remain Rust work.

## Second review

The reviewer confirmed the six earlier fixes. Two gaps remained in
the check. The [ledger](coverage.csv) tracks subsequent port work
separately from the results of that review.

### R2-1. The differential depended on unrelated sibling changes

I reproduced the failure on the merged publication 513a16a27.
The first difference was collide/lib.lsrk. I refreshed all 23 changed
game files and added three from the same publication. The joined
program was byte-identical before and after that refresh.

[The game manifest](oracle/game-source.json) now records the publication
and SHA-256 of each of the 324 copies. Every ordinary check validates
that complete set locally. Editing or adding a file or losing one fails
the comparison. The check has no P2_GAME dependency. A sibling crate
can advance independently. Base has its own rule and all four base
files still match the newest numbered snapshot, 006.

### R2-2. The quick oracle accepted a dropped effective mass guard

I reproduced the mutant with the previous vectors. It passed all 2,273
comparisons in the quick check. The new [single_mass_cases](oracle/row_audit.rs)
vary the diagonal over both zero signs, the adjacent subnormal on
either side, and a positive unit mass. Each case exercises one active
coordinate, for contacts and joints and with relaxation on and off.
The old impulse is nonzero. Removing the guard now yields eight
different answers in the committed cases. The full matrix is no longer
needed to catch this fault. The [seeds](oracle/mutations.tsv) include
all six edits from this round.

| Edit | Native mismatches in a separate copy |
|---|---:|
| r1 determinant threshold | 8 |
| r2 friction guard | 16 |
| n1 duplicate vertex loop start | 2 |
| n2 dropped single-coordinate mass guard | 8 |
| n3 reversed available friction subtraction | 21 |
| n4 finite mask | 2 |

Each copy exited 1 from `./check.sh audit` on numerical comparisons.

### Subsequent work on the scalar row

K now receives the count even for the standalone refresh helper.
It decides whether each operation needs bodies and which cells to
borrow. Two cells suffice, regardless of the distance between body
indices. The K window reads them in row order, keeps the working
copy, applies the transition, and returns the writes in array order.

New Rust cases exposed two wrong results when a row references one
body twice. Warm start must apply two kicks in sequence. Bounce
stages two velocities and the last write wins. Both now match.
Additional probes cover both orientations, same-body and nonadjacent
indices, explicit apply, and the no-read exits of bounce and solve.
The no-read probe passes a zero-length body slice to the actual Rust
methods under catch_unwind and records whether the index is read.

Rust still owns the enclosing SolverScratch vectors in src/solver.rs.
The integration bridge transfers the fields of the borrowed row and
the two cells K requests. The K row requires no heap allocation or
persistent pointer into a caller's memory.

### Result of the second review work

The active compiler and the merged compiler source were update 5,
91ed8193. The check ran in stages. It passed 2,415 Rust vectors on
three K test builds, wasm and native ABI, 51,350 additional generated
inputs, four buffer cases, all 131 named faults and all 76 skipped
entries. The final samples refused 127 of 130 changes across 20
implementation files. See [the equivalence arguments](mutation-survivors.tsv).

I also left six row methods in their original Rust form in a scratch
adapter and reran the trace. It failed its K reachability assertion on
record_contact, response, solve, targets, update, warm and window.
With the adapter restored all exports were reached. The integration
report still returns 1 on failures shared with stock Rust. The wide
scene reports differ on one completed scene's time classification.
The full [evidence](evidence.json) retains those results.

## First review history

[Evidence](evidence.json) records the compiler and reference identities
from the run. The reviewer's scratch directory was unavailable here.
I recreated the reported inputs from the descriptions in the audit.

### 1. Signed zero

I added the subnormal, two-body solve, the direct second-component
normal solve and the capture tie to [the Rust probe](oracle/row_audit.rs).
The initial regression set and four transport cases produced 20 wrong
answers before the fixes, including finite signed-zero differences.
The unilateral floor now returns positive zero on equality. Capture
takes the right operand on equal ordered values, preserving its sign.
The oracle compares every non-NaN float by its bits.

### 2. NaN and infinity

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

### 3. Accepted mutations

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

### 4. Evidence loss

The differential stage now writes differential.json and verified.json
under P2_SCRATCH. The report stage checks the compiler, reference,
joined program, snapshots and vector identities before assembling the
full tracked evidence. I compared the SHA-256 of evidence.json before
and after a successful differential run. It was unchanged.

### 5. Missing files

The ledger includes Cargo.toml, tests/earlier_rows.txt and all five
tests/main-durable inputs at rung 0. The report reads the pinned tree
and checks uniqueness, filenames, line counts and K paths. There are
75 Rust files and seven other files. Rust and Cargo read the fixtures
and manifest. The K code receives typed values or numeric buffers.
Rust owns saved-data decoding and the shape codecs.

### 6. Trace coverage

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

### Scope at the first review

The adapter still stores the row and body arrays, gathers and scatters
endpoint state and computes the second-point flag for the standalone
refresh helper. K owns the scalar transitions. The coverage row remains
partial. The engine lacks K owners for the full live world, retained
buffers and contact-world queries. A trace hit establishes execution
only. No file receives rung 3 credit.

### First review reproduction result

The final differential on 9d7587d8 passed 2,269 Rust cases, 51,350
additional native cases, four buffer checks, 74 skipped-entry controls
and 117 seeded faults. The published evidence includes the failures.
The report exits 1. Both stock and adapted tests fail the saved-world
reserved flag assertion. Both also fail the ignored expected panic and
the chain-end and warm-start controls. Six unconfigured sweep tests
require SWEEP_CASES. All 66 configured runs pass. The 20 Wharf tests
pass. All 16 paired groups agree on case results and assertion details.
