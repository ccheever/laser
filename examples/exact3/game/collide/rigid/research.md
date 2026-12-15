# Rigid source port study

## What ran

[observed] The [entry point](check.sh) joins the files in [modules](modules).
The game oracle is Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The compiler moved during this lane. The [evidence](evidence.json)
records the compiler pin exported for the run, the executable SHA-256,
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
The [level probes](oracle/levels.rs) use the development profile.
The private driver also constructs dyadics with extreme exponents for
the original Rust order method. Together with seeded ranges and the
fixed script this adds 2,838 vectors. The 3,922 packets pass in 63 groups plus one test of private
state and misuse on optimized native, ASan/UBSan with checks, Pilot
and wasm32. The digest is computed in K from the script inputs.
The native text including its newline matched the Cargo example.
Node read the same u64, 0x40daebf9e7dd8a75, from the wasm ABI.

[observed] An additional standalone build used only the joined source
in a fresh directory with RUST_TREE and EXACT3_BASE unset. The command
`laser build rigid.lsrk --release --lean --target=wasm32 -o rigid.wasm`
produced 148,609 bytes. WebAssembly.Module.imports returned an empty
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
copy of the records and functions. Base snapshot 006 supplies FNV and
radix formatting. No types file was edited. There is no local substitute
for another game's rigid logic. Signed checked dyadics, heap sorting
and the range sweep are local K implementations of work done by Rust
integer operations, Vec sorting and iterators. There is no external
crate dependency.

[observed] The audit exposed a quadratic scan in the earlier merge.
The new implementation reuses consumed start events for the active set,
sorts Y spans at each membership change and emits batches without
rescanning all inputs per point. See [the audit response](AUDIT-RESPONSE.md)
for the disjoint singleton measurements. The inclusive count benchmark
below covers a different operation.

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
1,048,576 calls were 827,937.5 ns for Rust and 1,506,437.5 ns for K.
The median paired K/Rust ratio was 1.69. A descriptive 95% bootstrap
interval was 1.68 to 1.73, using 10,000 resamples of 12 paired ratios
with replacement, Python Random(1).choices, sorted median indices 249 and 9749.
The order split gave 1.69 Rust-first and 1.69 K-first. The machine
was shared. Neither kernel allocates, the input is 65,536 bytes and
the joint maximum RSS was 2,064,384 bytes. That is a process figure,
with no attribution to either section. The K call crosses the ABI for
each range and Rust can inline. This baseline shows a regression on
this workload and does not isolate its cause.

## Historical runs before the independent audit

The observations below refer to earlier implementations and test sets.
The [audit response](AUDIT-RESPONSE.md) and [evidence](evidence.json)
record the new implementation and compiler run.

### First pinned audit

[observed] The first pinned run used compiler
378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe and rustc 1.100.1.
For each of native64 and wasm32 the production join had 1,647 of
2,501 CheckIr sites Lean-approved and 854 residual sites. The normal
Lean build gate passed with runtime checks. These numbers do not
constitute a proof of termination or behavioral equivalence.

[observed] The first 41 changes in [mutations.tsv](oracle/mutations.tsv)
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

[observed] The initial integrated runs passed 116 rigid checks in
development and 59 in release plus the two dependent checks per profile.
[Coverage](coverage.csv) counts 10 sources and two examples complete
and seven Rust tests and fixtures replayed, all at rung 3. The test
files are oracle material and do not count as K implementation lines.

### Independent audit preparation

[observed] The initial full rerun passed on the rollout compiler at
378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe and rustc 1.100.1. The silent
findings list had no entry for this crate. Local floating arithmetic
uses binary64 operands and explicit binary32 conversions. The vendored
binary32 literals are typed. Motion takes square roots of sums of
squares with the same scalar operation as the nonnegative branch of
[base_sqrt](../../../base/libm/roots.lsrk). The [base platform results](../../../base/libm/volume.json)
report zero sqrt differences on macOS arm64. This is supporting evidence
from the base port. Our motion checks compare against the game vectors.
The tile span uses integer binary searches over representable grid lines
for the Rust floor and ceiling choices. It makes no C math call.

[observed] The portable runner reads the compiler pin, executable hash
and Rust version during the run. Vectors and trace indices are regenerated
in scratch and compared with the committed bytes. I extracted a git archive
with no repository metadata and ran the full check and benchmark with
private output and cache directories. The crate diff stayed empty.
I also built with RUST_TREE, EXACT3_BASE and LANE_ROOT unset. Node
instantiated the resulting wasm with no imports and obtained
`0x40daebf9e7dd8a75`. Testing was on macOS arm64. Linux x86-64 remains
unverified here. The benchmark uses wait4 with OS-specific RSS units.

[observed] With the adapter absent, the original Rust library demonstrated
that the first north fold can skip a missing corner in a decoded height
receipt. The K refusal check now follows the order of the diagonal, each
edge and the conditional corner reads. A missing sample and a non-finite
line have distinct statuses. A bad window takes precedence over a broken
line. The guards also cover exact and excessive sizes, page counters,
overdrawn budgets, journal overflow and the order of competing charges.
Six [additional tests](oracle/refusals.rs) exercise public behavior on
both builds, including the corresponding panic messages.

[observed] Two probe setup attempts failed. A direct rustc invocation
without Cargo's build dependency paths gave `E0463: can't find crate`.
Using the same search paths as capture.py resolved it. The initial
short-circuit fixture overwrote the wrong length field. Decoding reported
`Invalid { at: 68, what: "the end of the value" }`. The fixture now
checks the little-endian four-byte count at offset 64 before dropping
the first key. The unmodified library and the adapter both pass.

[observed] Other Rust expectations are internal invariants. The merge
opens a range before finding its end. Each valid motion has an end frame.
Tile outlines construct edge indices 8 through 11, and integer tile
coordinates fit the finite binary32 range. The K versions iterate the
active cursors, construct an end frame, select a valid corner and convert
bounded coordinates directly. They expose no additional user refusal.

[observed] For the wider search I ran kmutate with seed 1 and the default
40-site cap on each local file, using `--root . --run 'bash oracle/mutant.sh'`.
I repeated the two affected files after changing the height checks.
The 15 files with 40 sites apiece and tally's 16 sites gave 616 trials.
The record declarations had zero sites. There were 555 initial refusals
and 61 survivors. The separate [retest log](oracle/wide-retest.tsv)
records one-based positions for those survivors. I applied the same
changes individually in scratch copies after adding assertions. Clean
baselines passed. Of the 61, 54 were then refused and seven had
[equivalence arguments](mutation-survivors.tsv). The retests include both
operands when the text is ambiguous. For example the upper-case formatting
flag is immaterial in decimal mode, while changing the radix is detected.
These are incremental results. That run used the 12-site cap by default. A separate
wide command now regenerates the larger sample from the current files. Counts include compiler refusals. Neither sample exhausts
possible changes.

### Earlier clean checkout results

[observed] I extracted commit 528d0e7bb with git archive. The full
run at that commit recorded rustc 1.100.1 (20ddd0171 2026-11-25),
the rollout commit and the hashes of the executable and joined source.
Both targets approved 1,675 of 2,566 sites with Lean, leaving 891 runtime
checks. All 134 local functions were entered in the supplementary
native replay. Entry marks establish execution, not branch coverage.
The original three-arm and wasm suites passed 62 vector groups plus
the private guards. The native and wasm digests agreed. The 107 traces
matched all 65,841 events. The original tests passed 116 in development
and 59 in release plus two dependent checks per profile.

[observed] All 46 hand-seeded changes caused at least one test failure.
These account for every nonzero exit in the command record. The regular
automatic run refused 189 of 192 changes. Equal range heads, equal
settlement counts and the face-2 tangent case survived. No trial timed
out in this run. The wider search and this sample overlap.

[observed] After the runner wrote its evidence, my outer zsh logging
command reported `read-only variable: status`. The variable was in
the interactive wrapper, outside check.sh. I inspected the completed
command log, compared the source hash, reran the directory comparison
and reran the benchmark from the archive. Both directory comparisons
were empty. The committed records were copied out of scratch separately.

## Follow-up to the independent audit

[observed] The [audit response](AUDIT-RESPONSE.md) maps findings F1
through F6 to changes, reproductions and measured outcomes. The four
refuted rows were marked partial before changing the implementation.
The new K packets for operations 17, 21 and 22 each exited 1 against
the old implementation and 0 after the fixes. The old native ABI
reported `rc=2 ok=0 ord=99` for both exponent probes. It now returns
`rc=0 ok=1 ord=2`. Rust's own order method generated the expected words.

[observed] The first decoded-span test wrote the wrong two offsets.
Both libraries failed `before.min.y.is_nan() && before.max.y.is_nan()`.
Correcting the offsets to 56 and 60 made the original Rust test pass
and exposed the old adapter's failure at the final comparison. Compiling
the nonfinite-level generator against release Rust produced
`Unrepresentable`, since that profile disables injected faults.
The development build now supplies those vectors. An isolated vector
generation helper initially omitted its package list (`NameError: name
'pkgs' is not defined`). It used the runner's package list on retry.

[observed] The first sweep test used a reserved identifier
(`LSR0002: expected binding name; found out`). The test now calls its
buffer chunk. A second guard tried to edit the grid while holding
an empty slice of it (`LSR1003: aliasing conflict on grid`). The
empty loan now comes from independent storage.

[observed] Commit 826aab8cf passed the full wide check from an archive
with private, initially empty Cargo and Laser directories. The
[run record](evidence.json) gives the compiler and Rust versions.
Native64 and wasm32 each approved 1,695 of 2,664 sites with Lean and
retained 969 runtime checks. All 51 nonzero command statuses belong
to deliberate changes rejected by the K tests. The 616-trial automatic
run and the 41 binding probes are separate. The archive directory
comparison was empty. All [coverage rows](coverage.csv) are unique
across the port.

## Second independent audit

[observed] The reviewer confirmed all 12 complete and seven replayed
rows and all six previous fixes. The remaining gap concerned the public
hex helper in the shared base dependency. The game calls the formatting
and checksum helpers. It never reads a four-byte field with this parser.

[observed] Before the refresh, the new assertion in the native driver
failed with `assertion left == right failed: +123`, left 65536, right 291
(exit 101). The K guard replay exited 1. With the old file under the new
directory name, the check printed `radix.lsrk matches base snapshot 005`
and `is stale, expected snapshot 006`. Appending a newline separately to
each refreshed file in scratch gave `matches no published base snapshot`.
With the snapshot tree absent, editing radix gave `differs from the
pinned base snapshot in oracle/base.sha256`.

[observed] A standalone build of 1446aced8 using LASER_PIN with K_PIN
and RUST_TREE unset produced a 115,344-byte object and an import-free
148,609-byte wasm module. The native ABI probe and guard replay passed.
Direct calls to the two wasm exports from Node gave 291 and 65536 for
`+123`, 291 for both on `0123`, 65535 for both on `ffff` and 65536 for
both on `++12` and `+12g`. The digest stayed `0x40daebf9e7dd8a75`.

[observed] The archive run of `./check.sh wide` on compiler 2f0700f0
verified both files against snapshot 006. Native64 and wasm32 each
approved 1,698 of 2,667 sites with Lean and retained 969 runtime checks.
All 52 nonzero command statuses in the [evidence](evidence.json) are
seeded test failures. Restoring the old plus handling failed one group.
The [audit response](AUDIT-RESPONSE.md#verification) gives the suite
and mutation totals. Directory comparisons after the wide run and
the count benchmark were empty.
