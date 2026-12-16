# Axis sizing study

Measure the fractional-track fixtures through optimized LayoutJob calls on
the same input sequence. Alternate stock and K runs, check width vectors,
report elapsed nanoseconds and peak RSS per process. Treat these pairs as
a baseline only. Include job and adapter costs. No replacement claim.

## Fraction search

Eight harvested width sequences passed native, forced ASan/UBSan and Pilot
after a failed run exposed a missing u64 conversion. The current join uses the
tracks group's math.lsrk and stages.lsrk. The shared conversion rounds
two-limb integers directly to binary32. Candidate indices are axis-local. Overlapping intrinsic searches
must reset every visited flex flag. This slice covers definite inputs only.

## Finalization

The same eight inputs now check the synchronous finalizer as well as the
incremental search. LayoutUnit addition and narrowing come from the
vendored layout unit. The synchronous path skips intrinsic flex expansion
when there is no definite basis. Allocation failure returns an out-of-unit
sentinel and the caller discards the draft. Subsequent traces add
overflow, gap and alignment comparisons.

## Resumable owner

The prefix array also indexes span groups, with key zero for the flexible
group. Item links keep collection order and allow the four-entry backward
search. The allocator releases all arenas on owner destruction. Local K
spread helpers keep the planned maximum in a per-track slot and pop the
dirty list in reverse order. Definite and intrinsic flexible searches
reuse candidate storage with a fresh count. The vendored layout API and
unit snapshot are supplied by the grid lead. No base helper was needed.

Initial three-arm runs matched 56 axes including per-step progress and
debug limit work. A separate native overlay passed grid and the default
block suite. An extra ignored block run found a failure on uncached seed
1. The stock run emitted the same two debug trees byte for byte.

## Differential coverage and regressions

The final corpus has eight original width vectors and 64 axis traces.
The axis harness compiles the original private modules alongside a
Rust driver. It records 3,885 calls, including a refusal before collapse.
The steps carry the progress tag, collection order and debug limit visits.
The replay also compares per-track limits, frozen flags, collapsed holes,
all alignment tags, saturated areas, edges and simple finalization. The
frame charges one credit before dispatch. The scheduling tests and the
fixture harness cover that outer loop. The axis trace itself has no
scheduler credit balance to mutate.

The first spread and stretch mutations survived the initial inputs.
A spanning-only group now distinguishes single and multi-track rules in
trace 56. Trace 24 applies stretch to several auto maxima. A private test
initially reported `FAIL test_gd_sz_recent: pilot=Ok(0)` in all three
arms because the synthetic group lacked an active minimum stage. It
now supplies the auto-minimum flag. The other private probes cover a
nonzero refusal slot, a stale frozen flag and exhausted arena pushes.
Probes fill budgeted stores to refusal and also use one-byte loans
for records too large to fit. Production uses growing arenas.
A separate test binary now disables allocation in the generated module
during collection, then restores it. A draft whose baseline push failed
must reject further contributions even after memory becomes available.

## Independent audit preparation

A joint build initially reported LSR0101 on LuWide. The join now reads
types before unit lib and core_power before percentage. The standalone
owner consumes the published track helpers. Sizing retains its own
per-track plan because the track draft interface caps a spread at
4,096 entries. The original sizing code also handles longer axes.

On the first updated build Cargo linked a previous native archive,
reporting `rust-lld: error: undefined symbol: laser_host__ko8_GdSizing_0c85732a183fa353_method10`.
The overlay gets a fresh target per run so generated owner symbols
and bindings come from the same build. All outputs live under the
configured target directory. The clean archive needs no Git metadata
for the port. The check records
the compiler pin from the environment, the binary SHA-256, the reference
revision and the actual rustc version.

A temporary instrumented build found that grid and block together
reached 58 of 60 functions and methods. They missed the owner intrinsic
method and its prefix query. The check now runs the same Rust trace
driver against the adapter and compares all 64 rows byte for byte.
A six-word read supplies the track state that the reference driver
reads directly. A separate generated-session test drives each trace
from the committed input words and checks each result.

A signed slice in an owner once failed with `native K build: unsupported
owner slice or mode`. The new compiler accepts an edited Slice[i64]
and a separate presence bit, making i64::MIN a valid line. K rejects
axes longer than INT32_MAX minus one before construction because the
prefix array has one extra slot. Item counts and indices cross the
bridge at full width and are checked before narrowing. Provider failure
beats a missing input record. Malformed output buffers and counts fail
before the step consumes a provider answer. Tests cover those priorities,
discard of refused drafts and reuse after destruction.

## Portable build

The fixed grid declarations are shared unchanged. A source join remains
necessary for records in call signatures, nested records, edited state
and explicit targets. The native owner is separate from the ordinary
join. The first compiler rejected the arena
build with `unknown type name 'LaserArena'`. The current compiler accepts
the original arena code on wasm32. The gate runs all 64 traces in Node
against both that module and the previous 32-row fixed-array variant,
with a 1 MiB stack. The Wasm driver renews its view after calls that can
grow linear memory. Native session lifecycle is tested separately.

## Wrong results and bypass detection

[The audit response](AUDIT-RESPONSE.md) traces the collapsed-row spacing,
signed-factor and release line overflow failures from the initial
differential run to the new checks. Positive factors alone can expand
tracks. The freeze search must still consider nonzero factors, including
a negative one when there is another positive factor. Reusing the
ordinary collapse rule in synchronous layout discarded real gaps and
shifted every later start. The paths now share positioning with an
explicit flag for simple finalization.

A numerical differential alone also accepted the original Rust answer.
The edge driver now requires the matching generated binding to complete
during each operation, even when the expected answer is a panic.
The control that runs the original Rust finalizer reproduces the exact
answers and misses the required K call. The regular integrated suites
run with the uninstrumented bindings.

## Measurements

[Raw samples](oracle/bench.csv) and [summary](oracle/bench.json) cover
eleven paired rounds of 2,000 complete jobs after warmup. Each round
runs the original fixture assertions. The K sample is between two Rust
runs whose order alternates. Both use optimized standalone drivers,
Cargo release libraries with LTO disabled, and the same job fixtures.
The native K owner is built separately with release optimization and Lean.

| Comparison | p25 | Median | p75 |
|---|---:|---:|---:|
| Integrated time relative to stock | +23.12% | +25.92% | +31.05% |
| Repeated stock time relative to stock | −8.44% | −3.48% | +0.41% |

These are from the Update 6 rerun (compiler 335a4d45) from a clean clone.
The host was quieter than in the first measurement, which gave +17.84%
for K against +17.37% for the control, with both ranges crossing zero.
Now the control interval spans zero and the K interval does not.
[observed] On this workload the integrated K path is about a quarter
slower than stock Rust. Rust therefore stays in place, as the
measurement rule requires. GNU
time reported 2,359,296 bytes peak process RSS for each sample. That
resolution cannot separate owner storage from process overhead. An
earlier Python wait4 probe included the launcher's high-water mark, so
the benchmark uses a separate system time child on both platforms. The
comparison includes FFI, copying and one-credit scheduling. It provides
no evidence of speed parity or isolated allocation costs.

## Supplemental failure

The regular grid and dependent block suites exclude no enabled test.
The additional ignored block tests were run on both trees. The output
below is from end_to_end_reuse_and_receipts.rs line 146.

```text
test bounded_runs_and_cancelled_restart ... ok
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
assertion `left == right` failed: uncached seed 1
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out
```

The first discrepancy in each run is node 5's key, SpaceId(11) versus
SpaceId(0). The complete left and right tree dumps match across builds.
Their joint SHA-256 is recorded under supplemental in evidence.json.
This failure remains unresolved in the pin and is excluded from passing
totals. The million-line clamp and link-map tests remain ignored.

## Independent fault sample

The seed 5 kmutate run tried 40 changes in each of the six production
files. The [initial results](oracle/kmutate.tsv) record one-based
positions. The column distinguishes repeated tokens on the same line.
The driver in [README.md](README.md) runs against fresh copies.

| File | Initially refused | New checks | Equivalent |
|---|---:|---:|---:|
| axis.lsrk | 38 | 1 | 1 |
| flex.lsrk | 39 | 1 | 0 |
| groups.lsrk | 38 | 1 | 1 |
| spread.lsrk | 36 | 4 | 0 |
| step.lsrk | 40 | 0 | 0 |
| owner.lsrk | 39 | 1 | 0 |

Seven of the eight new regression checks run through the named K
mutations. The eighth forces a real native growth refusal. Replacing
`if not ok: failed=true` with `if not ok: failed=false` in the
contribution method produced the following failure after restoring the
allocator.

```text
assertion failed: !s.contribute(0, 0, 1, &baseline).unwrap()
```

[The equivalences](mutation-survivors.tsv) include the previous seed's
unchanged comparisons. No sampled change timed out.

## Supplemental adapter sweep

A separate run compared 2,048 traces and 132,399 progress calls. The
reference and adapter streams both hashed to
`de5a35d2b9426e57cfc5bb611170093172121fb8e6c63333cb0647b44bf12171`.
These are 32 repetitions of the 64 shapes with different contribution
seeds. Some shapes do not consume random inputs. This is supplementary
to the committed vectors. From grid/sizing, reproduce with the same
environment as the main check.

```sh
python3 - <<'PY'
from pathlib import Path
import hashlib, os, shutil, sys
sys.path.insert(0,"oracle")
import check
from integration import overlay
dst=overlay(check.rust,check.build(),check.work)
probe=check.work/"oracle"
probe.mkdir()
shutil.copyfile("oracle/snapshot.rs",probe/"snapshot.rs")
s=Path("oracle/trace.rs").read_text()
(probe/"trace.rs").write_text(s.replace("let mut seed = 0x938a013u32;",
    "for trial in 0..32u32 { let mut seed = trial.wrapping_mul(2654435761);")+"}"+chr(10))
os.chdir(check.work)
ref=check.trace()
assert ref==check.trace(dst)
print(len(ref.splitlines()),hashlib.sha256(ref.encode()).hexdigest())
PY
```

## Third audit and Update 6

[observed] The third audit refuted three claims, and its findings changed
what counts as evidence here. Selected vectors had matched Rust while a
saturated i128 product still differed in release (G7). An adapter that
called K and then returned Rust's answer passed every comparison (G1').
And a 240-fault sample had missed two K faults that the vectors accepted
(G8). [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) gives the fixes. This section
records what they taught about the port.

**Release arithmetic is part of the contract.** Rust's finalizer multiplies
i128 weights and in release keeps the wrapped low 128 bits. K had computed
the true product. K now forms the low 128 bits and compares them signed, and
it reports overflow only in the checked mode that the adapter selects under
`debug_assertions`. [inferred] Any port of Rust code that does wide
arithmetic needs both build profiles as references, because they define
two different functions.

**Generated inputs, not chosen ones.** [sweep.rs](oracle/sweep.rs) runs one
million finalizer inputs and one million axes per profile against the
adapter. A panic is an answer that both sides must give. [observed] In the
clean run, release agreed on all 2,000,000 inputs with 0 finalizer panics,
59,563 axis panics and 58,766 length refusals. Debug agreed too, with
563,327 finalizer overflow panics. 226,291 axes had factors outside the
clamp range, but `Track::new` keeps axis weights below 2^63, so saturation
reaches K only through the finalizer. While I widened the generator it
found a contract difference that the vectors had not: Rust files an empty
or reversed contribution span, and K refuses it. The grid cannot send
one, so I recorded it as a limit rather than port Rust's handling of a
malformed range.

**Use of K is checked by changing K.** Comparing answers cannot show that
the adapter returns K's answer when K agrees with Rust. The check now
builds a second owner with 13 output edits and requires the adapter to
return the edited answers on 91 edge rows per profile and to fail the
million-input sweep. A1, which calls K and discards the result, matches
Rust and fails this control. A1 also fails the whole check from a clean
clone.

**Every kmutate fault, not a sample.** 1,727 faults over the six files:
1,623 refused by the replay and owner tests. Of the 104 survivors, applied
at each token position (142 edits), 44 were refused at the exact position
or by a new owner test, 31 changed only answers that the sweep sees, and
1 changed an allocation-refusal path. The 31 became 25 exported cases
that [cases.rs](oracle/cases.rs) replays against the owner without Rust.
The remaining 66 are equivalent programs, each with a reason in
[mutation-survivors.tsv](mutation-survivors.tsv). [observed] The
K tests refused 94% of all faults on the first pass. Of the 76 edits
that changed behaviour, 31 were caught only by the generated sweep.
[inferred] A generated differential
sweep, exported to replayable owner cases, is the cheapest way to close a
mutation gap in a resumable state machine.

**Authoring friction under Update 6.** Declaring an `Arena` inside a loop
body gives `LSR1005 cannot consume outer moved value inside a loop body`.
`laser build` reports no source line. `laser check` reports one, so I
found the cause by bisecting with check. The workaround is to move the
body into a helper function. The reproducer is in the lane BLOCKERS.md.
The mutation stage cuts the test file at each test, so a helper must
follow the test that uses it. The first clean run failed on this until
`1fcef788af` moved the helper.

**What the host still owns** is unchanged: Rust resolves tracks, styles,
repeats and coverage, and forwards contributions. K owns every operation
of `sizing.rs`. **Weak points:** the sweep covers what its generator
produces. Its generator hash is
`7dcfcb4c12eb193b137177416c8796c2592589aaf7a2815d52d2e678b97005a4`.
Custom profiles that set overflow checks independently of debug
assertions remain untested. Axes beyond 2,147,483,646 tracks are refused
rather than sized. macOS arm64 was unavailable.

**Timing.** The Update 6 rerun of `./check.sh bench` measured the K path
at a median +25.92% (p25 +23.12%, p75 +31.05%) against stock Rust. The
repeated Rust control measured −3.48% (−8.44%, +0.41%). Every sample
reported 2,359,296 bytes peak RSS. See [Measurements](#measurements).
[inferred] The cost is probably the per-step FFI and word copying of a
one-credit job rather than the sizing algorithm, but this benchmark
cannot separate them. The release-arithmetic fix adds a 128-bit product
per weight comparison in the finalizer, which these fixtures exercise
only lightly. Profiling is left to the integrated optimization pass.

## Placement.coverage seam

[observed] After the merge that published `shared/coverage.lsrk` and
`shared/lookup.lsrk`, the sizing adapter borrows the K placement owner and
reads each requested line with `covered_line`. The integrated check builds
the place group's libraries and the lead's coverage-enabled cells owner,
and lends that placement to sizing from the frame. Grid (65) and block
(181, 4 ignored) pass. The grid suite fails when the lookup is skipped,
replaced or pointed at the next line ([evidence](evidence.json),
`rung3.coverage_loan`). At most three grid tests react to coverage, and
each seeded fault is refused by one to three of them. [inferred] That is
thin. A generated auto-fit comparison of whole layouts, stock against
the overlay, would cover the seam the way the sweep covers sizing.

**What changed in ownership.** Before, the frame built two Rust ordered
maps and sizing looked each line up in Rust. Now the placement owner holds
the deltas in its K cursor table, and Rust only forwards a line and an
answer. One decision remains in Rust: `unwrap_or_default` turns an absent
line into zero. Sizing and placement are separate K owners and a session
cannot borrow another owner's arenas, so the default cannot move into K
without a published cross-owner form. NOTES.md says what would be needed.
[inferred] Cross-owner loans are the next language question here. Each
seam between groups otherwise leaves a thin Rust forwarder in the adapter.

**Harness friction.** The differential drivers compile the adapter inside
the stock sources, where `Placement` has no K session, and they feed
coverage deltas that no real placement produces. A small fixture
([lend.rs](oracle/lend.rs)) answers `covered_line` from the driver's map.
The source edits are in [lend.py](oracle/lend.py). The seam itself is
tested only in the integrated tree.

**Timing** on a noisy host (control +18.28%, p25 −38.45%, p75 +46.57%):
K, now covering both sizing and placement, measured +43.03% (+22.74%,
+106.01%) against stock Rust. The noise prevents attributing the change
from the previous +25.92% to placement.

## Fourth audit: compiler settings and the state after a panic

[observed] The fourth audit (REFUTED) found that the adapter chose
checked arithmetic from `debug_assertions`, that a panicking finalizer
left different rows from Rust's, that coverage sums trapped where Rust
release wraps, that an empty contribution span and item counts from 2^32
were refused where Rust answers, and that the integration applied the
placement migration twice. Each case is now an edge vector, run in all
four settings of debug assertions and overflow checks. Against the
audited adapter they fail; against this one they pass
([AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)).

**Method.** The sweep and the edge driver now set the two flags
independently and compare, after every call including a caught panic,
the caller's rows, the axis's public fields and every query, and the
operation an overflow panic names. Rust's results split by overflow
checks alone [observed]: the edge vectors of the build with only debug
assertions equal the release vectors byte for byte, those with only
overflow checks equal the debug vectors, and the sweep's counts of
panics, completions and refusals pair the same way. [inferred] Debug
assertions matter to this module only through the debug work charge.

**What the comparison found beyond the audit.** A refused line poisoned
the K session, so every later query panicked where Rust's state stays
readable. Rust's `area` answers reversed pairs it can index and fails
its subtraction from an end of zero before indexing. Both now follow
Rust. [inferred] The audit's sample and ours compared returns; the
state after an error is a second interface, and it is larger than the
first.

**Language friction.** Stable Rust cannot name overflow checks in `cfg`,
so the adapter cannot tell K which arithmetic to use. K therefore stops
where Rust would first overflow, with Rust's partial state, and the
adapter performs that one operation with Rust's operator: a checked
build panics there with Rust's message; a wrapping build returns and K
resumes. Resuming needs each stop to be re-entrant, which shaped three
K functions (a held sum in the fraction search, the summary's order,
the coverage sum before the track). The layout crates forbid process
state, so the adapter cannot remember a wrapping build between calls;
each axis or finalizer learns it again on its first overflow. [inferred]
A K-side build setting, or a compiler intrinsic that reports the Rust
caller's overflow-check setting, would remove both the probe and the
resume path.

**Weak points.** Panics other than integer overflow carry the adapter's
message, not Rust's; the sweep compares only that a panic happened. A
reversed contribution span still panics at a different call. The
generator covers what it draws: deltas near the i64 ends and item counts
beyond u32 come from a second stream at the rates in
[sweep.rs](oracle/sweep.rs).

**Mutation and time after the change.** [observed] kmutate over every
fault of the six files (1,926) left 75 survivors. Nine of them, in six
places, changed answers that no test checked:
* the sign test of the coverage sum;
* the recent-span merge for length-0 spans;
* the stage-2 flags;
* the length-0 group of an axis without singles;
* the first overflow kind in a wrapping state;
* a checked allocation failure.

Each now has a test. The other 66 are the same program
([AUDIT-RESPONSE.md](AUDIT-RESPONSE.md#mutations)). [observed] Eight of
the nine are in code added for this round's fixes. The stop and resume
path roughly doubled the states the tests must reach.

[observed] Eleven paired rounds under compiler 3214567e measured K at a
median +47.18% (p25 +5.76%, p75 +61.30%) against stock Rust. The Rust
control measured −6.06% (−11.96%, +13.16%). The earlier quiet run, before
the coverage seam and this round, gave +25.92%. [inferred] The workload
never overflows, so the stops do not explain the change. The checked
arithmetic every session now runs, and the placement loan, are the
likely costs. Neither was measured separately. Rust stays in place.

## Moving what Rust still held

[observed] After the fourth audit, two behaviours of `sizing.rs` were
still answered outside K. K refused a reversed contribution span. Panics
other than overflow carried the adapter's text. Both now come from K.
The previous section's weak points about them no longer hold.

**Reversed spans.** [observed] Rust's `Range::len` is 0 for `3..1`. A
nonflexible reversed span lands in the length-0 group and is applied to
its start track. A flexible one lands in the flexible group, whose spread
computes `end - first` in usize. With overflow checks that panics; without
them it wraps, and the scan runs until the space is used up or it indexes
past the tracks. K now reproduces each step: a `gd_sz_len` helper, a
subtraction stop before the spread's first entry, and index reports from
the spread and the fraction search. Three K tests, three mutation rows
and twelve edge vectors cover these paths. With reversed spans sent to
`contribution`, about 22,000 of the sweep's 1,000,000 axes moved from
completed to panicked, the same in Rust and K.

**Index panics.** [observed] The owner reports a row length and an index
through a new `fault` method. The adapter indexes a vector of that length,
so the panic text is Rust's own. The edge driver compares the full text of
every panic, and the sweep folds a hash of the text into the panic kind.
[inferred] Comparing the text, not only that a panic happened, is what
made the reversed-span differences visible. Before, both sides panicked,
but at different calls with different text.

**Language friction.** [observed] A K arena refuses a push once its length
reaches INT32_MAX (`repro/arena_len.lsrk` in the lane prints 2147483647).
Rust's `Vec` has no such bound, so this is the one behaviour of the row K
cannot match. [inferred] A 64-bit arena length, or a declared bound the
caller can check, would remove it. Reporting an index to the host so that
the host can panic is a second workaround in the same style as the
overflow stop. [inferred] A K panic that carries a Rust-formatted message
across the boundary would remove both.

**Mutation.** [observed] Fast samples of 40 faults in each of the six
files (seed 13) refused 237 of 240. The three survivors are the same
program. The native K replay alone refused 195 of the faults. It refused
none in owner.lsrk, which the replay does not join, so the owner tests
refused those 40.

**Weak points.** The timing rounds predate this change. The sample does
not try every fault, so the exhaustive runs of the last section are the
fuller record for code that did not change.
