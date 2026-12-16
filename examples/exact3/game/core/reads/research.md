# Presentation reads experiment

## Clock slice

[observed] The unmodified release crate and the Waiting setup in
tests/before.rs supplied two first deadlines and a shared second deadline.
The six steps include a repeat. Additional thresholds exercise zero,
the 32-bit boundary, u64 maximum and a deterministic generator. All 252
predicate results matched under the native ABI and in 16 three-arm tests.
Changing strict comparison to include equality failed. This isolated
measurement excludes scheduling and recorder cost. A scalar predicate owns
no heap. The initial paired process peaked at 2304 KiB including simulation.
See [raw pairs](clock.csv). The spread on this host precludes a speed claim.

[observed] The first harness build reported E0463. Cargo placed artifacts
under build subdirectories. Reading the JSON artifact paths fixed linkage.
The components macro also required CARGO_PKG_NAME in the rustc environment.

## Dependency recorder

[observed] The test-only unit beside read_routes.rs drives private Recorder
and Read in a scratch copy. Its 11 batches contain 537 operations and
ordered snapshots of both banks. A query builder alone left the dependency
list unchanged. Acquiring its iterator added the Value then Filter columns.
Seven fault masks suppress observations independently. Stale generations
stay outside the inline mask. The remaining batches include sparse masks
and deterministic mixed operations. The replay uses the landed World
allocator and a Transform as the presence carrier for the two-entity
fixture. The store supplies type-specific values in integration.

[observed] Matching the recorder snapshots alone missed one boundary.
Changing the spill limit from > to >= passed six tests because slot 4095
needs 63 spill words and the test loan had 64. The private exact-spill
case exercises two words with slot 191, then refuses 192 without changes.
The first integration run passed 186 unit tests but the suite returned
`558 passed; 1 failed; 17 ignored`. The registration test printed
`error: Bun 1.3.14 is older than the pinned Bun 1.4.5`. The adapter check
now selects the installed packageManager pin from the Exact3 checkout.

## Loan sequencing

[observed] The first complete adapter trial passed 887 core tests and
16 Drift tests. The two ignored measurements also ran in development
mode. The 64,000 owner rerun median of 39,197,244 ns missed the 7,680,000
ns release bar. Rest and unread medians were 411 and 1,663 ns. This run
used debug assertions. The final adapter check runs these two cases in
release mode separately.

[inferred] The first adapter still selected when to observe a resource
relative to the borrowed value. Moving acquisition order to gc_read_access
makes that choice testable in K. The callback-free K interface gives the
provider an operation and a phase. A failed resource loan never reaches
the success phase. Direct track_caller calls retain the original Rust
caller's diagnostics. The first attempt to return an observer closure
failed with E0700. Capturing a copy of the lightweight Read handle fixes
the lifetime without changing the guard's lifetime.

## Local dependencies and joins

[observed] No external library is needed. The gc_read_contract rule is
a local port of game/store/src/staging.rs contract for u32 capacities.
The merged game/store has no K implementation of this function. Its marks
and query kernels implement store concerns below this interface. The
read group calls neither directly. Within core the build uses shared
types once, World and staged, then the reads manifest. The World fixture
uses live entities and raw Transform words for the optional row and
generation checks. The rest of the Rust data is borrowed via the original
provider interfaces in the adapter.

[observed] Native sibling declarations on dc92ac9b admit GcEntity and
GcLifetime alone. They do not cover the nested GcReadRecorder or
GcProgress, or the explicit wasm32 target, so the common ordered join
is still needed. The directory and layout graph experiments informed
the reservation discipline. No source was copied from them. The
standalone recorder owns logical storage in explicit loans. It reports
a full bank before touching the refused entry. This avoids an arena on
Wasm and leaves physical reclamation with the lender. The integrated
adapter instead presents the same K operations with the existing Rust
frame layout. No benchmark isolates the cost of translating that layout.

## Paired baseline and joined build

[observed] The [dc92ac9b paired sample](clock-final.csv) used the same
Rust Waiting simulation and 42 thresholds at tick 201 for both arms.
The release binary alternated execution order. Each arm counted 90,000
true values in 420,000 calls over nine rounds. Median round times were
950,256 ns for Rust and 1,172,920 ns for K including the binding.
The median paired increase was 23.43%, with sample quartiles at 23.11%
and 24.19%. Both arms ran in one process with peak RSS 2,304 KiB.
The memory number includes the harness. It cannot attribute a difference
to either predicate. The first run's wider variation and contention on
this machine also limit the timing comparison. Keep the shipping Rust.

[observed] The lead's ./check.sh build joined 31 production sources
including all five reads files. The native64 and wasm32 builds each
approved 857 of 1,453 Lean sites and kept 596 checks. The group check
uses the smaller join described above so that this receipt remains
independent of changes in the other groups.

[observed] The recorder-only receipt before moving the access phase into
K covered 33 three-arm tests and 78 rejected mutations. The unmodified
core ran 887 tests with 19 ignored. Drift ran 16. The two assigned ignored
measurements were run separately, bringing the reads fixtures to 26 cases.
The second pass checks the expanded interface and supersedes this receipt.

## Integrated evidence

[observed] The final K code runs 34 tests on the three native arms.
All 83 mutations failed named tests. The mutation script exercises one
recording batch and all private tests per mutation and rejects any edit
that merely fails to compile. It caught the exact-spill case on the rerun.
The initial debug text mutation matched both a production string and a
test string. Restricting the edit to the binding made it unambiguous.

[observed] All 887 active core tests passed, including 74 doctests. The
default run ignored 19. All 16 Drift tests passed. A second filtered
run of the unchanged assigned tests matched all 113 lines of normalized
stock output including owner diagnostics, refusal text, counters and
order. It covers 24 active tests and lists two measurements. Full-size
games and fault seeds run through the native adapter. The three-arm
recording batches compare the observable read operations using small
loans. They do not execute general Rust games in Pilot or Wasm. The
private tests add misuse, cancellation, retry and capacity checks to
the Rust observations. Each script builds only under its scratch directory.

## Compiler change during verification

[observed] The first release run with access ordering in K ended after
the compiler changed from dc92ac9b to 378c10b8. Its final output was

```
  File "oracle/run.py", line 141, in <module>
    assert compiler == pin('compiler', digest(laser))
AssertionError
```

The check retained the previous receipt. I started a fresh build and
replay on 378c10b8 with rustc 1.100.1. The group and full joins kept the
same Lean counts. The small record import probe still failed with
`public record fields require a fixed-width integer` for a boolean
and `--target requires a standalone K or Beam source file` on wasm32.

[observed] The [378c10b8 paired sample](clock-378c10b8.csv) has medians
of 936,426 ns for Rust and 1,164,057 ns for K including the binding.
Across nine pairs the median increase was 24.44%. The same count of
90,000 held for both arms each round. Peak RSS was 2,304 KiB.

[observed] A separate scratch probe of the adapter linked the generated
native binding with its actual enum conversion, apply and lookup code.
Starting with zero through 96 distinct rows, I repeated them in reverse,
then appended and reduced four deadlines to 19. I also looked up the first
match in two concatenated runs of IDs from zero through the starting size.
All 97 lengths passed, crossing the eight-dependency and 32-ID windows.
This spot check is outside the automated test counts.

## Integration merge at 57ddbe47c

[observed] The 378c10b8 rerun on the earlier branch passed the active
core and Drift suites. The session ended during the release build,
before a new receipt was written. On resumption the integration branch
had added three store sources to World's allocator and staging inputs.
The new standalone check follows the World manifest through staged.lsrk.
Tree now publishes its observation mask in api.lsrk. The K recorder
accepts one bit at a time through gc_read_tree_effect. A private test
passes all six operations into a bank with exactly six entries and one
spill word. The Links column from two iterators takes one entry.

[observed] The original 31-source result above predates the new groups.
The expanded parent build with 118 sources stopped during native64
verification with the following diagnostic.

```
tree/batch.lsrk:114:4 (joined.lsrk:11624) LSR0105 type mismatch: expected `u64`, found `GcPoseCount`
```

The lead identifies two callers in Tree. The reads group uses neither.
The failure occurred before the aggregate wasm32 build. The independent
group check verifies both targets with the landed providers.

[observed] The [merged clock sample](clock-merged.csv) ran the same
420,000 calls per arm. Every count remained 90,000. Median elapsed
times were 7,658,246 ns for Rust and 8,206,569 ns for K including the
binding. The median paired difference was +45.85%, with a range from
-74.61% to +579.02%. The one-minute system load average exceeded 290
at the end. Peak process RSS remained 2,304 KiB. These timings are too
variable to estimate the cost of the new join. The earlier 378c10b8
measurement used the same predicate before the provider update.

## Compiler update 3

[observed] The coordinator published 2f0700f0 during the 378c10b8
mutation pass. I stopped that pass before evidence publication. The
driver reported `oracle/mutate.py ... died with <Signals.SIGTERM: 15>`.
The old candidate is excluded from the counts. I merged 9a723f226,
which includes the two Tree caller changes, and restarted the full check.
The independent integration and reference workspaces can now run
concurrently after the binding and native comparison succeed. Each
uses its own Cargo target with two build jobs in this lane. Both must
finish successfully before comparing the transcripts.

[observed] With update 3 the import probe accepts the target option.
The boolean field in the private recorder still precludes using
native shared declarations for its layout on both targets. The
production sources continue to use the lead's ordered join.

[observed] On 2f0700f0 the standalone group verified on native64 and
wasm32 with 186 of 313 Lean sites approved and 127 residual. All 35
K tests passed on all three arms. The Wasm replay matched 11 recorder
batches and 252 thresholds. The 140-source parent build at 9a723f226
passed both targets with 4,870 of 8,962 sites approved and 4,092
residual per target. The two Tree changes fixed the aggregate failure.

## Final integration and measurements

[observed] All 90 mutations compiled and failed named tests on 2f0700f0.
The K adapter passed 887 active core tests including 74 doctests and all
16 Drift tests. The 24 active assigned cases reproduced the normalized
113-line transcript. The two ignored cases passed in release. The rerun
bar is informational. In the automated run the test printed

```
N=64000 cell=rerun median=30979214ns per_scope=484ns bar=7680000ns MISSED
N=64000 cell=rest median=400ns per_scope=0ns bar=2000ns met
N=64000 cell=unread median=1472ns per_scope=0ns bar=2000ns met
```

[observed] For process memory I ran the two release suite executables
directly under /usr/bin/time with the same ignored filters and one test
thread. This excludes compilation. The adapter ran first. Each process
includes the game, provider storage and harness.

| Measurement | Rust | K adapter |
|---|---:|---:|
| Marks at 8,000 entities, µs | 46.6 | 54.6 |
| Marks at 64,000 entities, µs | 534.2 | 493.8 |
| Marks at 512,000 entities, µs | 8,274.5 | 18,067.0 |
| Rerun median, ns | 63,642,634 | 34,932,047 |
| Rest median, ns | 380 | 461 |
| Unread median, ns | 1,542 | 1,402 |
| Peak RSS, KiB | 721,480 | 723,288 |

Both missed 7,680,000 ns for rerun and met 2,000 ns for rest and
unread. Marks at the largest size took more than twice as long with
the adapter in this sample. Earlier stock medians included 21,748,131 ns
for rerun on this host. Load and variation preclude a speed claim.

[observed] The [final paired sample](clock-2f0700f0.csv) again counted
90,000 hits for each 420,000-call arm in all nine rounds. Peak RSS was
2,304 KiB combined. Median paired increase was 4.60%, ranging from
-82.64% to +934.03%. The back-to-back release runs and the predicate
samples are baselines for a repeat on an isolated machine.

## Pre-audit checks

[observed] The reference boundary fixture prints all eleven dependency
names, their diagnostic groups, optional columns, ordering against Lives,
mask transitions, instance identity and mandatory component results.
A real Row or Column at usize::MAX collided with the previous sentinel.
The adapter now checks a separate K presence result, preserving the
largest native payload even when the value equals the sentinel. Ordinary
schema slots and entity indices are limited to u32. K checks the fields
selected by each operation before narrowing and returns Refused on a bad
request before considering cancellation. A bad observation sent directly
to the ABI returns a reserved target and cannot mutate either bank.

[observed] The first automatic mutation run missed the exact output length
and four diagnostic spellings (Row, Resource, Tick and Reset). The new
K test takes the expected names from the Rust boundary transcript and
checks each name at exact capacity and one byte short. A Tree guard
mutation is equivalent for every mask that Tree can return. See
[the survivor analysis](mutation-survivors.tsv).

[observed] The 140-source parent build from an archive of 9ed09c71f
passed native64 and wasm32 with RUST_TREE unset, approving 4,872
of 8,966 sites on each. The independent reads build approved 188 of
317 sites with 129 residual on each. Running the benchmark in the
archive preserved the hit count in all nine rounds. The Python wait4
measurement includes memory inherited across fork before exec. The
22,272 KiB peak is not directly comparable to the old time utility.

[observed] Three session mutations survived initially. Two now have
direct checks for the inactive, unowned initial state and a logical
mask occupying exactly the lent storage. The remaining edit changes
the initial value of ok. Both arms assign the operation result before
testing ok. The accepted edit is listed with its reason in the TSV.

[observed] The adapter audit builds a separate private test after the
unmodified core, Drift, assigned and measurement runs. It compares all
537 snapshots and the boundary transcript from the same probe used on
stock Rust. Then it repeats the probe once for each exported reads
binding with an early return in that binding. The injected branch must
print its marker and the test must fail or produce a different vector.
The harness treats a missing marker as an audit failure. Nonzero
answers are used where a default value already equals the correct one.
The scratch copy restores read.rs after building that test executable.

[observed] The [automatic mutation report](mutation-results.tsv)
collects the final pass for each of the five files. Clock has one
possible edit. Each other file used the default 40, seed 1. The
unchanged copy passed for each run. Of 161 faults 159 were refused,
two were equivalent, and zero timed out. The command returned nonzero
for the two files with surviving edits. The recorded line and source
of each edit match the final implementation.

[observed] The next merge at aa1a78cb3 added liveness.lsrk before
World staging. The reads group takes this unchanged prefix through
staged.lsrk. In a new git archive of 9be568c25, both builds without
RUST_TREE approved 193 of 326 Lean sites with 133 residual. The
earlier 140-source result belongs to the preceding parent snapshot.

[observed] The 170-source combined build at 9be568c25 passed native64
and wasm32 with 5,943 of 10,804 sites approved and 4,861 residual.
The release measurements passed as tests. Marks measured 44.3, 468.8
and 21,850.5 µs for 8,000, 64,000 and 512,000 entities. The timing
fixture reported

```
N=64000 cell=rerun median=35044989ns per_scope=547ns bar=7680000ns MISSED
N=64000 cell=rest median=450ns per_scope=0ns bar=2000ns met
N=64000 cell=unread median=1332ns per_scope=0ns bar=2000ns met
```

[observed] The full archive run on Linux x86-64 passed 40 three-arm
tests and rejected all 95 explicit changes. The additional adapter
probe reproduced the stock trace and boundary results. Every one of
the 27 exports under reads/join was reached and its early return was
refused. The core suite passed 887 active tests with 19 ignored. Drift
passed 16. The 24 active and two separately measured assigned cases
all passed. Comparing the complete reads directory before and after the
run found identical names and SHA-256 hashes. I copied evidence.json
from the printed output directory. Running the lead's ledger script
with --groups in scratch returned one matching aggregate claim for
each of the six assigned paths, using its own terminal-line convention.

## Two independent audits and compiler Update 5

[observed] Stock Rust and the prior adapter produced different answers on
17 of 21 new boundary observations. At 2^32, has and contract raised
`read loan within u32: TryFromIntError(PosOverflow)`. Row acquisition
raised `invalid read arguments` even for MissRow. At 2^62 stock also
panicked in contract, with `attempt to multiply with overflow`. The
pre-fix K replay failed test_gc_read_wide_row on all three engines,
40/41 passed. The old release Wasm check reported two E0531 errors
and one E0425 for Look. See [the audit response](AUDIT-RESPONSE.md)
for the regression checks.

[observed] The merged compiler 91ed8193 approves 198/334 sites on
each target with 136 residual. With RUST_TREE unset, the combined
196-source core build passed with 6,732/12,238 approved and 5,506
residual per target. The separate group build also passed without
RUST_TREE. The check now records both compiler and checker digests.
It uses Cargo JSON for rlib paths and disables release LTO for
compatibility with the separate rustc link on macOS.

[observed] Running oracle/faults.sh across all five files returned
nonzero for recorder, read and session. The initial six surviving
changes included two that changed behavior. A slot of 2^38 has
word index 2^32. With the bounds check removed, narrowing aliases
word zero. The first invalid subtree step can produce Lives if its
guard is removed. After adding tests I repeated the two affected
sweeps with the same seed. The new [combined results](mutation-results.tsv)
record 157 refusals and four equivalent edits out of 161 with no
timeouts. The sweep still exits nonzero for surviving equivalent
edits. [The notes](mutation-survivors.tsv) explain all four.

[observed] The 91ed8193 [paired before sample](clock-91ed8193.csv)
produced 90,000 hits per arm in all nine rounds of 420,000 calls.
Median paired time increased 5.47%, with a range from -20.93% to
+166.88%. Combined peak RSS was 24,148 KiB. This includes a run
of the generated duration checks before timing. The shared host's
variation precludes a speed claim.

[observed] The adapter release fixture measured 48.9, 452.9 and
11,356.3 µs for marks at 8,000, 64,000 and 512,000 entities.
The rerun target was missed again.

```
N=64000 cell=rerun median=33330456ns per_scope=520ns bar=7680000ns MISSED
N=64000 cell=rest median=371ns per_scope=0ns bar=2000ns met
N=64000 cell=unread median=1362ns per_scope=0ns bar=2000ns met
```

[observed] The complete check ran on Linux x86-64 in a git archive
of game/core at 866ee733d. Before and after hashes and filenames matched.
The stock and adapted release Wasm checks passed. The paired harness
matched Rust for all 1,000,022 rates. All 45 three-arm tests passed.
Node matched 11 batches and 252 predicates. The 110 named seeded
changes each failed at least one test. The adapted core passed 887
active tests with 19 ignored by default. Drift passed all 16. The
24 assigned active cases matched the stock transcript. The two
ignored timings passed separately. The private adapter probe matched
all 42 boundary observations and 537 recorder snapshots. It rejected
an early return in each of the 30 exported reads bindings.

## Third audit and compiler Update 7

[observed] The audit confirmed all six rows. I merged 03cc742837 and
compared the shared inputs with 549c1a092f. Tree's api.lsrk has the
same SHA-256 on both, f80254cce1de84dce7c639bc0c4649782ff18ef95bff8f22495b874fadacf05d.
The joined library now hashes to
f079709bc4f1146c326c8842f0387a125eada91e1c124102a3b34e6ed141ae87.
The earlier a330bb3b digest predates the Tree change. Compiler 3214567e
approved 210/346 sites on each target, with 136 residual. The new
receipt records each input and checks the digests again before saving.

[observed] I ran the six accepted edits separately on the entire
assembled K suite. J, K, M, N, Q and T each gave 45/45 on the old
tests. The control with the new tests gave 50/50. Each edited program
gave 38/50 with one named failure and eleven failed recorder batches.
The shorter mutation run inside check.sh uses one batch per edit.
Each of these six then failed twice, in the named case and that batch.
Both runs require complete test entries in the version 2 JSON report.

[observed] The separate sweep of recorder.lsrk and read.lsrk under
3214567e rejected 37/40 and 40/40. The recorder exit was nonzero
for the same three equivalent changes. For clock.lsrk, access.lsrk
and session.lsrk the recorded sweeps under 91ed8193 still apply.
Their implementation and cases did not change. The [pins](mutation-pins.tsv)
identify those runs and each source digest. No sampled change timed out.

[observed] I compared the new panic-hook output before changing the
adapter. Both the missing and stale Value calls reported
core/src/tests/read_routes.rs:372:50 in the old adapter and
store/src/lib.rs:764:37 in stock Rust. The patched probe matched
the stock file, line, column and text. K's two diagnostic phrases
also matched independently. The provider handles the final refusal
after the optional get found no row. It repeats that failed lookup.
The successful path does not repeat the lookup. The comparison of
locations is specific to require. The general transcript continues
to normalize test thread identifiers and panic sites.

[observed] The [paired before sample](clock-3214567e.csv) used nine
rounds of 420,000 calls per arm. Every arm returned 90,000 hits.
Median elapsed times were 1,704,099 ns in Rust and 6,999,838 ns in K.
The median paired increase was 298.51%, ranging from -68.25% to
+769.37%. Combined peak RSS was 22,692 KiB. This shared-host sample
shows no evidence of a speedup.

[observed] The 243-source combined build with RUST_TREE unset passed
both targets. Lean approved 7,409 of 13,317 sites with 5,908 residual.
All 881 public functions appeared in the combined Wasm exports. The
group's own archive check passed the two release Wasm compilation
checks. Node ran the K replay. All 116 named edits were rejected.
The integrated Rust suite passed 887 active cases and ignored 19.
Drift passed 16. The 24 active assigned cases matched stock and the
two ignored releases ran separately.

[observed] The marks fixture measured 48.9, 501.1 and 12,418.4 µs for
8,000, 64,000 and 512,000 entities. The test reports missed targets
without failing.

```
N=64000 cell=rerun median=34261449ns per_scope=535ns bar=7680000ns MISSED
N=64000 cell=rest median=461ns per_scope=0ns bar=2000ns met
N=64000 cell=unread median=1993ns per_scope=0ns bar=2000ns met
```

[observed] The clean archive at 96a631cf54 kept identical filenames
and SHA-256 digests throughout the full check. The integrated probe
matched the stock trace, all 48 boundary lines and both K diagnostic
phrases. It rejected all 30 early returns. I compared the 13 production
sources from the saved evidence with the actual bytes at 549c1a092f.
Every digest matched. The core ledger with --groups --newlines agreed
on the status, rung and line count of each of the six paths exactly once.
