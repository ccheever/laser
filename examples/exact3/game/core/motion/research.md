# Motion port study

[observed] The first slice compared the high and low tick words from 225
Rust cases with all three K arms. A comparison alone had no Lean deletion
sites. Cargo places artifacts in per-package directories on this machine.
The harness reads the dependency directories from Cargo JSON.

The baseline workload is a sequence of fraction calls on the same recorded
inputs in optimized Rust and K. Alternate order, compare bit checksums and
report each pair and peak process RSS. Timing is descriptive only.

## Sampling

[observed] The vendored math shader expander runs as K on Wasm. It reads
the committed typed tokens, emits the eight CPU functions and converts
the same input to WGSL. The check compares both outputs and the entire
Rust text. The adapter exposes this constant via include_str. The
imported math sources are unchanged. Only the generated functions get
the core prefix for the joined library. No native record import removes
a join here. The math records contain nested fields and flags.

[observed] All 19 arm comparisons passed. Initial reduced mutation inputs
missed the doubled denominator and far interpolation (both printed
`5/5 passed`). The low bit of the generator alternated regularly. The
replay now uses the high bit for precision and includes the interleaved
far cases, including one negative extreme with a smaller positive end.
All 22 changed programs failed tests. The shader mutation also changes
the expansion and the text. No GPU ran.

[observed] [Raw pairs](oracle/baseline.csv) cover 64 passes over 28,404
samples. Timings include a K ABI call per fraction. Rust took about 11 ms
and K about 15 ms per run. Both processes peaked at 9,984 KiB including
the harness and input. Both kernels use scalar temporaries. Process RSS
includes launcher costs and cannot isolate small changes. No shipping
speed claim follows.

## Deadline index

[observed] The two ordered maps in Rust require exact owner keys and
latest-first traversal. K uses two treaps on one dense table, with
backlinks to repair a moved tail and inline links for arbitrary-length
binary keys. This takes the dense deletion approach of the directory
example and reserves the publication prefix before editing either tree.
The priorities depend only on insertion order. A degenerate tree
remains possible. No bound on worst-case traversal time is claimed.

K controls the storage requests, key packing, edits, replay policy, copy,
contraction and counters. Rust supplies backing words, the outer shared
reference, and traversal of user look values. The private Rust running
iterator materializes owned Owner values from the K cursor so no reference
into K storage escapes. A caller must hold the exclusive root through
publication and discard its job on a trap. Staging decisions precede
the corresponding host callbacks. The original frame driver owns late
publication injection, just as at the reference pin.

[observed] The initial adapter run failed one check with
`error: Bun 1.3.14 is older than the pinned Bun 1.4.5` and
`test result: FAILED. 558 passed; 1 failed; 17 ignored`. The unmodified
registration test passed when the existing pinned executable was put
first on PATH. The adapter now resolves it from package.json.

## Replay and transfer

[observed] The reference harness takes every_case, cases, the Bells game,
the retarget generator and the two Timed scenarios from the pinned test
files. The large integer-phase product has a compact representation. Rust
checks every input first and writes one repeated result tuple per duration
and curve. K expands each tuple over all 65,536 phases, retaining the Step
and nonzero-phase conditions. All 503 phase tests passed all three
arms. The original component-distance checks, nonfinite panics and
quaternion interpolation still execute in their own Rust tests.

[observed] No looks implementation was present in the integration snapshot.
The oracle-only projections in oracle/projections.lsrk check the incoming
track end, finite fields and curve tags against the same Rust inputs.
They are outside the production join. The key index is local to motion.
It needs two simultaneous orderings, explicit relocations and private
staging. It uses no separate data map or base helper. The generator uses
gd_utf8 from the lead's vendored data prelude. The copied math files
are types.lsrk, shader_fns.lsrk, shaders/expand.lsrk and shaders/mix.def.

[observed] A duplicate-publication mutation first survived with output
`3-arm parity test edge_retry.lsrk: 5/5 passed`. Insufficient remaining
capacity masked the missing consumption of the sealed batch. With enough
space for a second publish, the mutant fails test_gc_motion_retry in all
three arms. The six edge tests also cover key compaction, release
thresholds, staging refusal, read cancellation, copy isolation and overlay
short circuits. Wasm compared 6,411 binary key outputs across 4,096 edits
with a separate lexicographic reference. The two 800-row traces took about
471 seconds in the initial isolated three-arm test. The pilot copies even
read-only slice arguments. That test time does not measure native frame cost.

[observed] The [joined repeat](oracle/joined.csv) had medians of
9.06 ms Rust and 13.98 ms K. The median of paired K/Rust ratios was
1.64. Peak process RSS was 9,984 KiB for both. The machine was shared and
the caller may inline the Rust operation. The result includes generated
K ABI guards. It is insufficient to separate instruction costs from call
overhead or to assess integrated simulation speed. No optimizer or
compiler change is proposed.

[observed] The 28-source combined core at this checkpoint built on native
and Wasm with 940 of 1,779 Lean sites approved. The motion-only count is
221 of 490 on each target. The remaining operations retain checks.
Approval does not prove arithmetic equivalence, tree ordering, or atomic
publication. The vectors and mutations exercise those separately.

## Authoring and verification limits

[observed] The two indexes need one atomic change across identity and
end order. K uses integer offsets into word arrays on both targets. A
typed store supporting disjoint loans for a row and its parent would
remove the manual layout and the obligation to repair links on movement.
The tests exercise relocation with long keys and a small shared prefix.
They do not exhaust the u32 address space. The Rust shell provides the
actual storage on request. Capacity in the public development counter
measures logical row slots and can differ from heap bytes reserved by Vec.

[observed] The differential run checked 542 tests across three arms.
It compared 28,404 Wasm samples and 65 Wasm frames, with 6,926 staged
and 5,696 running rows. A separate binary-key run exercised embedded
zero bytes and keys spanning multiple blocks. The K mutation checks
rejected 22 sampling changes and 33 changes to the keeper. The failure
criterion requires a failing test, so compilation errors earn no credit.

## Integration

[observed] The clean run of ./check.sh passed using Bun 1.4.5. The
adapter replaced the sampling and deadline bodies in a scratch copy.
It checked the test sources against the reference before invoking Cargo.
The original core tests passed 887 with 19 ignored. The dependent
exact-game-clips passed 99 with 4 ignored. Neither package had a failure.
Core ran all 36 assigned cases, including 14 sampling, 5 deadlines,
2 track deadline and 15 track phase tests. This establishes rung 3
for the six motion rows. No independent review has been performed.

## Pre-audit rerun

[observed] The reference files contain 2,058 newline characters. The
brief counts an additional line per file. The ledger now matches wc -l
and checks every total against Rust on each replay. All four original
test sources stay in the replayed category. There was no motion entry
in SILENT-FINDINGS. The four vendored math files match the a4758abd
snapshot byte for byte. The generator now binds constants to typed f32
locals before arithmetic. This leaves the WGSL unchanged.

[observed] The unmodified shader macro emits inline functions. The
first refusal probe produced `FAIL test_gc_refusals_audit` and
`3-arm parity test audit.lsrk: 5/6 passed`. Under rustc -O all 672
cases returned success. The game's Cargo workspace checks overflow even
in release builds. With -C overflow-checks=yes on the Rust callers,
84 cases panic in exact_track_past and 68 in exact_track_fraction.
The remaining 520 accept both calls. All six focused tests then passed.
The K guards preserve early exits even when the subsequent subtraction
would underflow. The Rust shell asserts the K decision before calling
the ordinary shader body.

[observed] A clean archive of d2fc05b64 built native and Wasm release
artifacts with RUST_TREE unset. Each target retained 286 runtime checks
and Lean approved 236 of 522 sites. The initial rerun in a scratch copy
was interrupted before completion. Only the complete archive run counts
towards current integration evidence. The previous benchmark and combined
core measurements above describe the earlier compiler.

## Independent mutations

[observed] I used kmutate with its default 40 seeds on each of the
four join entries. The [trial log](oracle/mutations.tsv) contains 240
trials including repeats, or 160 distinct source edits. The initial
column is the command result. A nonzero exit alone does not distinguish
a rejected program from a failed assertion. The original 55 hand-seeded
tests still require a failed K test. The final column incorporates
rechecks in fresh copies, with the test name or repeat trial recorded
where applicable.

The sampler's first pass reported four survivors. The repeat reported
five, including different results for three earlier refusals. The
first trial's x > zero change was accepted on both the repeat and a
direct retry. Treating this as equivalent accounts for both signed
zeros. New tests cover an exact maximum whole tick with a start phase
of one, a signed-zero tie, extrapolation at the negative scaling
threshold and a full precision fraction above one. The Rust probe gave
2136122890 and 1065353216 as the last two result words. The additional
odd phase test rejects losing the lowest bit in the checked subtraction.
The guard pass fell from four survivors to three.

For index.lsrk the first pass reported `28 refused, 3 timed out,
9 SURVIVED`. Mutating a parent link can make a later walk cycle.
A separate one-rotation test now inspects the links first. All three
timeouts failed this test on retry. The other tests cover both choices
of promoted child, a moved predecessor, an insertion whose key changes
offset and the last valid cursor. For deadlines.lsrk the initial
`34 refused, 0 timed out, 6 SURVIVED` prompted checks for absence
before growth in release mode, empty replay credit, the last unit of
work, corrupt sealed extents and stale rows. All non-equivalent
survivors now fail tests. The eight equivalent edits have individual
[explanations](mutation-survivors.tsv). These trials sample possible
mutations of the implementation. They cannot establish equivalence for
arbitrary new inputs.

[observed] The focused rotation, structure, keeper and sampler runs in
a second clean archive of 6d86e68b1 passed 1, 5, 11 and 8 tests
respectively. These 25 tests overlap the full check. The audit ran with
RUST_TREE unset and verified the files' hashes afterward. The initial
archive used d2fc05b64 for the full check. Subsequent commits leave that
production join and the comparison of the committed fixtures unchanged.
The run host was Linux x86-64. macOS arm64 was unavailable. The harness
uses standard Python file operations and shell read loops and converts
macOS peak RSS from bytes to KiB.

[observed] The [Update 2 benchmark](oracle/audit-bench.csv) repeated the
fraction workload from the same archive with compiler 378c10b8. All ten
paired checksums matched. The medians were 35.17 ms Rust and 46.54 ms
K, with a median paired K/Rust ratio of 1.61 and a measured peak of
10,752 KiB on both sides. The large variation between pairs on this
shared host precludes attributing the change in elapsed time to the
compiler.

## Compiler change during the archive run

[observed] The compiler changed from 378c10b8 to 2f0700f0 while the
deadline mutations were running in d2fc05b64. Both Cargo suites passed
against the library built at the start, including the 672-case adapter
probe. The receipt correctly refused this run with
`AssertionError: compiler-pin changed during run`. The archive file
hashes still matched. The new driver checks the compiler binary digest
as well as the pin, runs the supplemental cases in the full replay and
limits simultaneous K replays to two. The next archive uses 01a52eee4,
which contains 2f0700f0. Its Rust-free build again approved 236 of 522
sites on both targets.

[observed] The [Update 3 benchmark](oracle/update3-bench.csv) ran in the
same fresh archive. Its medians were 20.92 ms Rust and 29.42 ms K, with
a median paired ratio of 1.39. Peak process RSS was 10,752 KiB for each
arm. All ten checksums matched. As before, individual times varied under
load and this microbenchmark includes the cost of the ABI boundary.

[observed] The complete 01a52eee4 archive run exited successfully with
the same pin and binary digest throughout. The archive's motion files
matched their starting hashes. All 556 tests passed on three arms.
The 55 hand-seeded mutations failed runtime tests. The 65 Wasm frames,
6,411 binary key outputs and 28,404 samples matched. The unmodified
tests passed 887 in core and 99 in clips, with 19 and 4 ignored. All
36 assigned cases ran. The separate comparison through the linked
adapter reproduced all 672 Rust results, including the panic flags.
The final receipt covers only the six motion rows.

## Two independent audits and compiler Update 5

[observed] The two reviewers agreed on all six paths at rung 3. Their
accepted edits and direct boundary probes exposed gaps. The original
empty-loan tests trapped at indices 5, 0, 19 and 19. The old expander
returned two bytes for a literal starting at byte zero. The same tests
now cover these inputs in the portable check. The new data helper
initially failed to link without base_validate, base_digits and
base_find. The committed snapshot supplies all three. No generated
sampling code needs a Rust input to build.

[observed] The fresh [mutation trials](oracle/update5-mutations.tsv)
sampled 40 changes per production file. The four initial refusal
counts were 36 in sampling, 37 in guards, 39 in index and 32 in
deadlines. There were no timeouts. The reverse-order endpoint at
-1e38 needs its own extrapolation case because the source has two
comparisons on one line. The repeated sampling run rejected 37 of 40.
Seven of eight individual deadline reruns failed their new assertions.
The remaining eight edits across all files preserve behavior. The
seeded trials exercise a subset of possible source changes.

[observed] The new seeded native harness compares three million
sampling results. It matched 86,572 NaNs by class and every other
result by bits. One million binary keys including empty values and
4,096-byte values round-tripped across staging and publication. This
tests the ABI separately from the multi-row ordering and editing
workload on Wasm. There is no runtime grammar in either assigned file.

[observed] The first archive run at 422300a79 completed 567 three-arm
tests and rejected all 64 fixed mutations. A manual diagnostic Cargo
build reused the active adapter target during doctests. rustdoc lost
its extern library and 33 examples failed. The extra probe compared
16 files successfully but flagged the absence of gc_sim_tracks_moving
from the core suite. The suite does not call that API. The paired
frame probes do call it. The revised check requires that call, units
and the overlay operation there, and copy and size in the core suite.
Each group of witnesses must include both sampling and deadlines.
The final run uses a separate fresh target.

[observed] The [Update 5 benchmark](oracle/update5-bench.csv) ran in
the clean 422300a79 archive. The ten checksums matched on 1,817,856
fraction calls per process. Median elapsed time was 17.79 ms for
Rust and 29.75 ms for K. The median of paired K/Rust ratios was 1.45.
Both arms peaked at 9,984 KiB including the launcher. Variation on the
shared host limits comparisons between compiler revisions.

[observed] In an isolated scratch copy I kept the static link, removed
the copy of deadlines.rs and left the sampling module on Rust. All
887 nonignored core cases passed. The probes matched 16 files, including
the refusal flags. Neither directory contained a marker. The binding
check failed after the byte comparison. The final symbol lists also
reject these recorded directories. This is the original overlay
bypass tested independently of the built-in stock controls.

[observed] The full check in a fresh 8b696cc67 archive passed on Linux
x86-64. All files under motion matched their pre-run SHA-256 digests.
Rust 1.100.1 and compiler 91ed8193 stayed pinned throughout. Lean
approved 241 of 528 sites on both targets and retained 287 checks.
All 567 three-arm tests passed and the 64 fixed edits failed runtime
tests. Core passed 887 cases with 19 ignored, including all 74 doctests
and all 36 assigned cases. Clips passed 99 with four ignored. The test
bindings recorded successful calls to 28 distinct native symbols from
core and 29 from the linked probes. All 16 probe outputs matched.
