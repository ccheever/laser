# Rigid source port study

## What ran

[observed] The [entry point](check.sh) joins the files in [modules](modules).
The game oracle is Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The compiler moved during this lane. The [evidence](evidence.json)
records the rollout pin read for the run, the executable SHA-256,
the game rustc version and the host. The first 47 cases checked only
the low count word. A second checkpoint replayed 2,408 cases in 38
groups. The current suite extends both, with a separate single digest
group to keep Pilot work bounded.

[observed] [capture.py](oracle/capture.py) links each recording driver
against both libraries. All 107 integration cases emitted packets and
the 65,841 event records matched byte for byte. The index covers 39
height, 34 tile, 18 tile-face, 14 motion and two digest cases. It includes
2,433 packets, with 1,084 distinct window, motion and cold watch probes.
The trace also compares watch counts, refusal details, budget state,
revision history and change and listing order. Saved data is represented
by byte length and FNV, geometry by the test script's fingerprint.
This can miss a collision. The saved snapshots and part fingerprints
are native evidence. The three-arm replay does not replay all 65,841
events from serialized storage.

[observed] [private.rs](oracle/private.rs) includes the pinned arithmetic
and patch modules. A local read-only accessor exposes both mantissa
limbs, sign and exponent. A trait supplies the private fault query for
the rounding calls with NONE. [public.rs](oracle/public.rs) records real
receipt reads, successful and refused charges, failed sample updates,
repair, settlement, tile replacement, shape changes, errors and poses.
Together with seeded ranges and the fixed script this adds 2,804
vectors. The 3,888 packets pass in 62 groups plus one test of private
state and misuse on optimized native, ASan/UBSan with checks, Pilot
and wasm32. The digest is computed in K from the script inputs.
The native text including its newline matched the Cargo example.
Node read the same u64, 0x40daebf9e7dd8a75, from the wasm ABI.

[observed] An additional standalone build used only the joined source
in a fresh directory with RUST_TREE and EXACT3_BASE unset. The command
`laser build rigid.lsrk --release --lean --target=wasm32 -o rigid.wasm`
produced 142,086 bytes. WebAssembly.Module.imports returned an empty
array. The native and wasm examples can compute the digest without
access to a Rust runtime or the test vectors.

[observed] The [staging script](oracle/adapter/stage.py) copies the test
tree and builds a replacement lib.rs from declarations, the four original
unit-test modules and [the adapter](oracle/adapter). A byte comparison of the staged tree
found all seven test files, both example sources and all 13 Rust source
files of physics/sources unchanged. All four unit modules were present
verbatim in the staged lib.rs. Integration runs
all of the pinned crate's tests, including nine unit tests in development.
The one dependent is exact-game-physics-sources. Its runtime test exercises
accepted heights and part slots and its second test is a compile-fail
doctest. The evidence does not establish independent review, exhaustive
equivalence, performance parity or end-to-end wasm Cargo integration.

## Ownership and reuse

[observed] K owns the revision protocol in [revision.lsrk](revision.lsrk),
including the tentative charges, provenance proof, dirty-cell set,
span growth, refusal rollback and commit decision. It can run against
loaned buffers without Rust. K emits keys for reads from the game,
including boundary clipping, and decides writes, settlement, changes
and listing order. The adapter services these requests, retains Rust
Data types and traits for the original save path, and crosses the ABI
for callbacks. It allocates variable-sized buffers and stores the
resulting journal and receipt fields in the game. The PagedMap, Shared
and Layer dependency APIs remain in use for the Rust integration.
A K application must supply the same storage and callback services.
There is no general-purpose K persistence layer in this crate.

[observed] The vendored core and spatial declarations, tiles types,
library and queries are byte copies of the game ports. Collide source,
types, wide, near, pair and placed match the coherent set published in
game/tiles/vendor/game/collide. This keeps tiles and rigid on a single
copy of the records and functions. Base snapshot 004 supplies FNV and
radix formatting. No types file was edited. There is no local substitute
for another game's rigid logic. Signed checked dyadics, heap sorting
and the merge cursors are local K implementations of work done by Rust
integer operations, Vec sorting and iterators. There is no external
crate dependency.

[inferred] One cursor per input range trades allocation simplicity for
more work on sparse disjoint lists. Each emitted key scans all the
ranges. Rust merges active spans. This port can lose time on large
range sets. The ABI also incurs page lookups and separate calls for
samples, corners and callbacks. The count benchmark cannot estimate
those costs. The Rust code remains the shipping implementation.

## Friction and failed runs

[observed] Early rustc harness attempts hit E0463 until Cargo's build
output directories were on the dependency search path, E0624 on the
private Faults query and a missing CARGO_PKG_NAME for the test drivers.
Only the harness changed. In K a duplicate declaration led to a duplicate
Lean function number. Renaming the private entry to rg_dyadic fixed it.
Integer-only record imports could not express the nested floating-point
records in the shared sources. Joining preserves the vendor definitions.
K needed explicit u32 shift-count literals and a two-limb implementation
of i128 checked arithmetic.

[observed] The first wasm link failed with `undefined symbol: __multi3`.
The length products use wrapping multiplication after a bound from the
u32 length or an explicit division guard for retained bytes. The enlarged
test dispatcher later failed with `wasm32 Lean certify gate failed
(1737/2897 sites Lean-certified)`. Moving the error string loop alone
gave 1740/2898. Splitting the remaining operation groups passed. A test
loan held over a header write triggered LSR1003. A separate empty loan
fixed it. No compiler changes were made.

[observed] The first state driver assumed a write of negative zero
became the stored value. Reading back the accepted sample showed
canonical positive zero and fixed the next expected tally. The mutation
audit exposed missing second-axis 8,192 boundaries, private arithmetic
values lost to narrowing, missing empty-extent and stale receipt probes,
and insufficient checks of debug faults. A hand-seeded change to the
two excluded height stencil corners survived the first extended run,
`SURVIVED if field and ((dx== -2    if field and ((dx== -1`.
The order of the internal 14 keys now has explicit checks. A rerun
exposed `AssertionError: {('journal.lsrk', '98', 'or', 'and')}`.
Both axes overflowed at the tested corners. Independent single-axis
edge probes now cover all four ways to leave i32. A second listing
vector checks the exact sequence of all 36 distinct parts on a filled
grid. An unobserved layer tests provenance before either budget.

[observed] A development sweep during replay helper changes reported
`the command does not pass on the unchanged copy` on its last files.
Those runs seeded nothing. The final sweep requires a positive baseline
and the expected trial count for every file.

## Timing and allocation

[observed] The named workload [inclusive_cell_count](oracle/bench.rs)
compares the low count word for 4,096 signed ranges, repeated 256
times per pair. It alternates Rust-first and K-first, checks the same
checksum and uses black_box on the input and output. Release Rust and
clang -O3 with contraction off ran in one process. In the
[12 raw pairs](oracle/bench.txt), the median elapsed times per
1,048,576 calls were 1,100,125 ns for Rust and 1,844,063 ns for K.
The median paired K/Rust ratio was 1.73. A descriptive 95% bootstrap
interval was 1.48 to 1.84, using 10,000 resamples of 12 paired ratios
with replacement, Python Random(1), sorted median indices 249 and 9749.
The order split gave 1.56 Rust-first and 1.78 K-first. The machine
was shared. Neither kernel allocates, the input is 65,536 bytes and
the joint maximum RSS was 2,048,000 bytes. That is a process figure,
with no attribution to either section. The K call crosses the ABI for
each range and Rust can inline. This baseline shows a regression on
this workload and does not isolate its cause.

## Final audit

[observed] The [recorded run](evidence.json) used compiler
378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe and rustc 1.100.1.
For each of native64 and wasm32 the production join had 1,647 of
2,501 CheckIr sites Lean-approved and 854 residual sites. The normal
Lean build gate passed with runtime checks. These numbers do not
constitute a proof of termination or behavioral equivalence.

[observed] All 41 changes in [mutations.tsv](oracle/mutations.tsv)
caused failing three-arm test results. The 41 exit codes of one in
the command log are these intentional negative runs. The separate
kmutate sample ran on every local implementation file with up to
12 changes per file and the committed vectors. The record-only
types file had no sites. Of 180 trials, 174 were refused, five
[equivalent edits](mutation-survivors.tsv) survived, and one timed
out. The output was `window.lsrk: 12 seeded, 11 refused, 1 timed out,
0 SURVIVED`. On line 14 changing the loop guard from lo < hi to
lo <= hi lets the search repeat with lo == hi and no progress.
The unchanged program completed. The audit reports this timeout
separately. The automated sample includes compile-time refusals and
is not exhaustive.

[observed] The final integrated runs passed 116 rigid checks in
development and 59 in release plus the two dependent checks per profile.
[Coverage](coverage.csv) counts 10 sources and two examples complete
and seven Rust tests and fixtures replayed, all at rung 3. The test
files are oracle material and do not count as K implementation lines.
