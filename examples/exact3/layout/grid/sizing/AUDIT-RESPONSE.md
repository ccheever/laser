# Grid sizing audit response

## Moving what Rust still held (compiler 3214567e)

After the fourth audit, two behaviours of `sizing.rs` still lived outside K.
K refused a reversed contribution span that Rust files. Panics other than
integer overflow carried the adapter's message, not Rust's. Both are now
K's. No Rust step remains between two K calls, and the adapter keeps no
table, sort, cache or formatter.

### Reversed spans are filed as Rust files them

Rust's `Range::len` is 0 for `3..1`. Rust files a nonflexible reversed
span in the length-0 group and applies it to `tracks[start]`. It files a
flexible one in the flexible group, where the spread computes
`end - first` in usize. That panics with overflow checks. Without them it
wraps to "spanning", and the scan runs until the space is used up or it
indexes past the tracks. The fraction search walks past the tracks the
same way. K now does each of these steps itself:

* `gd_sz_len` in [flex.lsrk](flex.lsrk) is Rust's `Range::len`. Groups,
  gaps, the spread's space and the single step use it.
* [groups.lsrk](groups.lsrk) files a span in the length-0 group only when
  it is empty and not flexible.
* The spread stops with the subtraction kind (`GD_SZ_SUB`) before its
  first entry, and the adapter performs Rust's own `-`. A wrapping build
  resumes the scan.
* The spread and the fraction search report the index where Rust's
  index panics.

The owner accepts every span that Rust accepts. It refuses only `3..1`
or `1..3` beyond the slots, where Rust's `contribution` indexes out of
bounds. New K tests `reversed_spread`, `reversed_search` and
`reversed_group` cover the three paths. Each has a mutation row and an
edge vector. The sweep now sends reversed spans to `contribution` as
well as to the two queries.

### Index panics carry Rust's message

The owner has a new method, `fault(edit dst: Slice[u64])`. After a call
that fails where Rust indexes past a row (`need`, `intrinsic`,
`contribute`, `area` or `step` result 5), it gives that row's length and
the index. The adapter then indexes a vector of that length at that
index, so the panic is Rust's own, for example `index out of bounds: the
len is 3 but the index is 5`. The adapter computes nothing else. The edge
driver now compares the full panic message for every panic, not only
for overflow. The sweep hashes the message (FNV-1a) into its panic kind,
so two panics with different messages no longer count as a match.

### What still stops the row

`sizing.rs` stays `partial` ([coverage.csv](coverage.csv)):

* A K arena refuses a push when its length reaches INT32_MAX. So an axis
  holds at most 2,147,483,646 tracks, where Rust's `Vec` takes as many
  as memory allows. The lane's BLOCKERS.md names this capability, and
  `repro/arena_len.lsrk` reproduces it (it prints 2147483647). It holds
  back no line of K. It bounds every row the six files keep.
* The adapter's `AxisSizing` has no pub `tracks` or `gap` field. No code
  in the crate reads them, and K's queries answer for them.
* The place group's `covered_line` returns `Option<i64>`, so the adapter
  re-encodes the cells owner's reply code. NOTES.md asks for the raw
  reply.
* macOS arm64 was not run.

### Counts from the clean run

`./check.sh` ran unmodified from a fresh `git clone` of the branch at
`de18dd769c`, with `CARGO_TARGET_DIR` outside the clone, under compiler
3214567e (binary sha256 `186e554d…`), Rust `fa6a2bcc` and rustc 1.100.1,
on Linux x86-64. It exited 0 in 13 min 22 s and left the clone
unchanged. [evidence.json](evidence.json) is that run's file.

* Lean: the optimized owner had 423 approvals and 151 residual checks.
  The layout join had 654 and 190.
* K tests: native-o3, ASan/UBSan and Pilot each passed 118 tests. They
  are 8 width vectors, 64 axes with 3,885 progress calls, and 46 private
  tests. Both Wasm modules passed the 64 axes in Node.
* Seeded mutations: all 115 rows failed their named test on all three
  arms.
* Owner: 96 lifecycle rounds, 64 reference traces and 25 exported cases
  passed, as did the readable-state, fault and allocation refusal tests.
* Edge vectors: 120 rows in each of the four settings matched Rust,
  including every panic message. The R9 controls failed for all ten
  adapter entries.
* Sweep: 1,000,000 finalizer inputs and 1,000,000 axes agreed in all
  four settings:

  | Setting (debug assertions, overflow checks) | Finalizer panics | Axes done | Axis panics | Axis refusals |
  |---|---:|---:|---:|---:|
  | release (no, no) | 0 | 859,793 | 81,381 | 58,766 |
  | debug (yes, yes) | 563,327 | 837,501 | 104,726 | 57,714 |
  | debug assertions only (yes, no) | 0 | 859,793 | 81,381 | 58,766 |
  | overflow checks only (no, yes) | 563,327 | 837,501 | 104,726 | 57,714 |

  Compared with the fourth audit's table, 21,633 axes (22,430 with
  overflow checks) moved from done to panic. Those axes now send a
  reversed span to `contribution`, and Rust and K both panic later on
  it. The refusals are unchanged.
* Integration: grid passed 65 tests, including the ignored ones. Block
  passed 181 with 4 ignored. The seam controls failed as before.

### Mutation sample

The fleet limits mutation sweeps to `kmutate --fast` with 40 faults and
two jobs, for files whose K or vectors changed. All six files changed.
Each sample (seed 13, tree `de18dd769c`) used the native K replay as the
fast stage and the owner tests as the full stage:

| File | Faults | Refused | Survived |
|---|---:|---:|---:|
| groups.lsrk | 40 | 40 | 0 |
| axis.lsrk | 40 | 39 | 1 |
| spread.lsrk | 40 | 38 | 2 |
| flex.lsrk | 40 | 40 | 0 |
| step.lsrk | 40 | 40 | 0 |
| owner.lsrk | 40 | 40 | 0 |

The fast stage refused 195 of the 240 faults: all 40 in each of groups,
flex and step, 38 in axis and 37 in spread. It refused none in owner.lsrk,
which the native replay does not join, so the owner tests refused those
40.

The three survivors are the same program, and each has a row in
[mutation-survivors.tsv](mutation-survivors.tsv):

* `axis.lsrk:76` changes `flexible` in the idle spread. The idle spread
  is replaced before spreading starts, and nothing reads it before then.
* `spread.lsrk:81` changes `replace: false` to `true`. At stages 4 and 5
  a track without a limit has its base as its size, and every earlier
  proposal for that row is the base plus a nonnegative increase. So the
  maximum with the base is the stored proposal.
* `spread.lsrk:154` changes `span.end<span.start` to `<=`. A spread never
  holds an empty span.

[kmutate-runs.tsv](oracle/kmutate-runs.tsv) records the samples beside
the earlier exhaustive runs, each with its tree and hashes.

## Fourth audit (laser 03cc7428, compiler 3214567e): F1 to F6

The verdict was REFUTED, and `sizing.rs` is recorded `partial`. The
coordinator asked for one change of method and five fixes. Each finding
below names the vector or test that now refuses the old behaviour.
`./check.sh` runs every check, and [evidence.json](evidence.json) now records
the clean run in [the first section](#counts-from-the-clean-run).

### The method: four compiler settings and the state after a panic

Before this round the sweep and the edge vectors ran two builds: release
(debug assertions and overflow checks both off) and debug (both on).
They compared only whether a call panicked. Now one generator drives
Rust and K in all four settings, set independently with `rustc -O
-Cdebug-assertions=… -Coverflow-checks=…`
([edge_check.py](oracle/edge_check.py) `CONFIGS`). After every call,
including a caught panic or a refusal, they compare what the caller can
still read:

* the finalizer's `&mut [Track]` rows (base, start, frozen, collapsed);
* the axis's public fields (`inner`, `cyclic_percentages`,
  `ratio_minimum`, `fit_range`) and every query: `needs_definite_pass`,
  `track_span`, `area` over three span shapes per track, and
  `positioned_edge` at every line near the axis and both i64 ends.

The new comparison found one more difference at once, besides the
audit's. A refused line (an invalid track length) poisoned the K session,
so every later query panicked, while Rust's state stays readable and
requests the same line again. Axis case 0 of the sweep showed it.
K now keeps the draft after a refusal. Only an allocation failure
poisons it.

The sweep draws 1,000,000 finalizer inputs and 1,000,000 axes from one
seeded generator (sha256 `c6cb8d1b…` of sweep.rs, seed
`6a09e667f3bcc909`) and builds Rust and the adapter four times. All four
agreed call by call, including the state after each panic:

| Setting (debug assertions, overflow checks) | Finalizer panics | Axes done | Axis panics | Axis refusals |
|---|---:|---:|---:|---:|
| release (no, no) | 0 | 881,426 | 59,748 | 58,766 |
| debug (yes, yes) | 563,327 | 859,931 | 82,296 | 57,714 |
| debug assertions only (yes, no) | 0 | 881,426 | 59,748 | 58,766 |
| overflow checks only (no, yes) | 563,327 | 859,931 | 82,296 | 57,714 |

Every finalizer panic is an integer overflow panic, and its message
(the operation) matched Rust's. The check requires the wrapping
settings to panic less than the checked ones in both the finalizer and
the axis. The 108 edge rows of each setting pair the same way:
release and debug-assertions-only are byte-identical, as are debug and
overflow-checks-only.

### F1. The placement migration is applied once

[integration.py](oracle/integration.py) now calls the place group's
published `overlay` and nothing else from the place or lead directories.
That overlay installs the placement and repeat adapters and applies the
coverage migration to the frame and the stock sizing module once. Sizing
then copies its adapter over `sizing.rs`. The check asserts that the
frame sets `repeat_flags` and lends the placement exactly once, and that
no coverage map remains in the frame, the placement adapter or sizing.
The cells owner with the coverage method comes from `place/check.sh build`
as published; the check records the hashes of the four staged libraries.
`seams.covered_cells()` and `seams.placement()` are no longer called.

In the clean run grid passed 65 tests (ignored included) and block 181
with 4 ignored. The seam controls failed as before: 2 grid tests when
the lookup is skipped, 3 when the answer is replaced, 1 when the next
line is read. The staged libraries' hashes are in
[evidence.json](evidence.json) (`rung3.placement_libraries_sha256`).

### F2. Overflow follows overflow checks

Stable Rust cannot test overflow checks in `cfg` (`cfg(overflow_checks)`
is unstable on rustc 1.100.1, error E0658). The adapter now asks Rust's
own arithmetic instead:

1. Every session runs checked. K stops at the first Rust operation that
   overflows (multiply, add, negate or subtract), with Rust's state at
   that point, and reports which operation it is (`step` result word 0
   is 4, word 5 the operation; the finalizer returns its sentinel and
   `overflow()` names the operation).
2. The adapter performs that operation with Rust's operator on
   `black_box` operands. With overflow checks it panics, with Rust's
   message, where the original panics.
3. Without them it wraps and returns. The adapter calls the new owner
   method `wrapping()` and repeats the step. K resumes from where it
   stopped with wrapping arithmetic. The finalizer reruns from the
   untouched input instead.

K resumes exactly: a stopped weight sum holds the wrapped result and
the step that resumes stores it once ([flex.lsrk](flex.lsrk) `pending`);
a product overflow stops before the freeze scan advances; the summary
raises the base to the limit (the only change Rust makes before its
product) and adds its totals after the product; the line's coverage is
summed before the track is filed. K tests `resume_freeze`, `resume_sum`,
`resume_product`, `resume_summary`, `resume_fraction` and
`resume_coverage` check each stop and its resumption. The owner test
`overflow` checks that a stop leaves the session usable, stops again
until `wrapping()` and then reaches the release answer.

The adapter keeps nothing between calls. A first version remembered in a
static that the build wraps; the integrated block suite refused it
(`no_process_state_and_interleaved_sessions`), as the layout crates
allow no process state.

The audit's case is edge vector `F2`, with `F2-low` (its case 21) and
`M6` (its M6 witness). Against the audited adapter
([edges-head-2.log](#evidence-of-failure)) all three panic with debug
assertions on and overflow checks off, where Rust returns 13, 1 and 6;
with the settings the other way round they answer where Rust panics.
They now match in all four settings.

### F3. The rows after a finalizer panic

The finalizer copies K's rows back into the caller's tracks before it
performs the overflowing operation, so a panic leaves the rows Rust
leaves. For F2 with both settings on, Rust and the adapter now both leave
[(2,0,false),(3,0,false)]; the audited adapter left both flags set. The
edge driver prints the rows after a panic and the sweep compares them
after each of its 563,327 finalizer panics in each checked setting.

### F4. Coverage sums, the sweep's deltas and the false equivalence

K sums the coverage deltas as Rust does: wrapping without overflow
checks, stopping before the track is filed with them. The audit's six
pairs are edge vectors (`audit F4 …`) on its axis. In release the
audited adapter panicked at call 2 on (MAX, 1) and (MIN, −1), where Rust
completes after 19 calls; they now match in all four settings.

The sweep now draws one in eight deltas from i64::MAX, i64::MIN,
MAX−1, MIN+1, −MAX and 2^62. A second random stream keyed by the case
supplies them, so the main stream and the exported case ids are
unchanged.

Row 34 of mutation-survivors.tsv claimed that negating the coverage sum
was the same program. It is not: subtracting MIN from zero overflows
where adding it does not. The row is gone. K test `resume_coverage`
refuses the negated sum (MAX+1 overflows, MAX−1 does not) and the
groups kmutate run below confirms it.

### F5. Empty spans and item counts beyond u32

* A contribution for an empty span is filed as Rust files it, in its own
  length-0 group. K's grouping visits the singles, then the length-0
  group, then longer spans by length and then the flexible spans, as
  Rust's group order does. An empty span at the end line panics where
  Rust's indexes past its tracks, with nothing changed, and the session
  stays readable (owner result 5). A baseline contribution reads only the
  start of its span, as Rust does. Edge vectors `audit F5 0..0`,
  `1..1`, `2..2` and `0..2`; K tests `empty_span`, `exact_boundary`,
  `trapped` and `group_order`.
* The item count is a u64, as Rust's usize is on this host; the
  collect index is reported whole. Edge vectors `audit F5 items` at
  2^32−1, 2^32, 2^32+1 and usize::MAX; K test `wide_collect`; the owner
  accepts `u64::MAX`.
* The sweep now contributes empty spans and, from the second stream,
  draws item counts of 2^32−1, 2^32, 2^32+1 and usize::MAX (one axis in
  four with no tracks, one in 8,192 otherwise).

The audited adapter panicked on all of these where Rust answers
([evidence of failure](#evidence-of-failure)).

A reversed span remains a named limit. Rust files it and then indexes
with the reversed bounds in later stages; it panics some calls later,
at a call that differs between release and debug. K refuses it at the
contribution and the adapter panics there. Both panic, at different
calls. The grid never sends one.

### F6. The absent-line value is K's

The owner's `step` takes the placement owner's coverage reply for the
requested line: code 1 for an absent line, code 2 with the stored delta.
K decides that an absent line adds zero and refuses any other code
(owner test `guards`, codes 0, 3 and u32::MAX). The adapter forwards
`Placement::covered_line`: `None` becomes code 1 and `Some(d)` code 2 with
d. That accessor belongs to the place group and returns `Option<i64>`,
so it drops the cells owner's code; NOTES.md asks for the raw reply so
the adapter can forward it unchanged.

### Mutations

Every file of mine changed this round except `spread.lsrk`, and the tests
changed for all six, so I ran `kmutate` over every fault of all six
again, with the command in [the README](README.md). kmutate copies the
tree per fault, so it ran in a snapshot of the branch:
groups, axis and flex at `c05b92423f` (their text has not changed since),
owner, step and spread at `395cc641d5`.
[kmutate-runs.tsv](oracle/kmutate-runs.tsv) records each run with the
hashes it ran on: the file, the joined K, the tests and vectors, the
compiler pin and the compiler binary.
[kmutate-survivors.tsv](oracle/kmutate-survivors.tsv) lists every
survivor.

| File | Faults | Refused | Survived | Now refused | Same program |
|---|---:|---:|---:|---:|---:|
| groups.lsrk | 484 | 466 | 18 | 5 | 13 |
| axis.lsrk | 444 | 410 | 33 | 4 | 29 |
| flex.lsrk | 217 | 209 | 8 | 0 | 8 |
| owner.lsrk | 392 | 386 | 6 | 0 | 6 |
| step.lsrk | 122 | 122 | 0 | 0 | 0 |
| spread.lsrk | 267 | 257 | 10 | 0 | 10 |

One axis fault (`next_growth` seeded at 1) timed out, which counts as
detected. An owner run at `c05b92423f`, before the tests below, left 29
survivors. They showed what the owner tests did not check: a fresh
session's `overflow()`, `wrapping()` on a poisoned session, a step's
allocation failure (with and without a refused line), the reset of the
stop kind, the trapped result, the baseline guards and the collect index.
The owner tests `readable` and the allocation part of `refusal.rs` now
check each. The collect index now lives only in the u64 count, so a
mutant of the owner's index answer fails on the second collect instead of
after 2^32 calls.

The nine survivors refused afterwards:

* groups 57 (`&` to `|` in the coverage overflow test): K test
  `resume_coverage` now adds a delta of the other sign.
* groups 161 (length-0 spans left out of the recent-span merge above
  4,096 tracks, as Rust merges them): `exact_boundary`.
* groups 213 (stage 2 active without auto or max-content minimums):
  new K test `stage_flags`, which checks every stage against Rust's
  `stage_has_work` for all 32 flag sets, each group key and each mode.
* groups 263, two faults (the length-0 group skipped when there are no
  singles): `group_order`.
* axis 124 and 212, three faults (a wrapping state reporting a later
  overflow, or clearing the first): new K test `first_kind`.
* axis 318 (a checked run that fails to allocate reported as an
  overflow): `refusal.rs` now runs the allocation failure checked too.

Each is also a row of [mutations.tsv](oracle/mutations.tsv) (112 rows,
seven new; the owner fault is the owner test's), and the check requires
each row's named test to fail on all three arms. The 66 same-program
survivors each have a row in
[mutation-survivors.tsv](mutation-survivors.tsv), renumbered to this
text. Two are new: the initial `empty_group` and `trapped` values,
which nothing reads before it writes them, and the idle `held` value of
the fraction search, read only after a stop sets it. Row 34, which claimed
negating the coverage sum was equivalent, is gone (F4).

### Evidence of failure

The new edge vectors were run against the audited commit's K and adapter
with this round's driver ([scratch logs, not committed]). With neither
setting on, `audit F4` (MAX,1) and (MIN,−1), `audit F5 0..0`, `1..1`,
`2..2` and the three item counts above 2^32 failed. With both on, the
same failed, and F2, F2-low and M6 left the frozen flags set. With debug
assertions alone, F2, F2-low, M6, E01 and E03 panicked where Rust
answers; with overflow checks alone they answered where Rust panics.

### Rerun under compiler 3214567e (Update 7)

`./check.sh` ran unmodified from a fresh `git clone` of the branch at
`cdac6207b9`, with `CARGO_TARGET_DIR` outside the clone, under compiler
3214567e (binary sha256 `186e554d…`), Rust `fa6a2bcc`, rustc 1.100.1, on
Linux x86-64. It exited 0 in 10 min 43 s and left the clone unchanged.
[evidence.json](evidence.json) is that run's file.

* Lean: the optimized owner had 408 approvals and 159 residual checks;
  the layout join 647 and 195.
* K tests: 115 on each of native-o3, ASan/UBSan and Pilot (8 width
  vectors, 64 axes with 3,885 progress calls, 43 private tests). Both
  Wasm modules passed the 64 axes in Node.
* Seeded mutations: all 112 rows of mutations.tsv failed their named
  test on all three arms.
* Owner: 96 lifecycle rounds, 64 reference traces, 25 exported cases,
  the readable-state and allocation refusal tests.
* Edge vectors: 108 rows in each of the four settings matched Rust. The
  K-skipped controls (R9) failed for each of the ten adapter entries:
  the call mask names every entry, the altered K owner changes every
  answer the adapter returns, and the finalizer bypass and the
  discarded-result control are refused.
* Sweep and integration as above. The extra ignored block test fails on
  the reference and on the overlay with identical trees, as before.

Mutation counts are from the kmutate runs above, under the same
compiler; they are not part of `check.sh`.

## Placement.coverage seam (compiler 3214567e)

The lead published the coverage map in K (`shared/coverage.lsrk`,
`shared/lookup.lsrk`) and the placement owner serves it. Until now the
adapter took the frame's Rust `BTreeMap` and looked each line up itself.
Now `step` borrows `crate::placement::Placement` and reads the requested
line with `covered_line(axis, line)`, which asks the K placement session.
These are the edits the lead specified. No Rust map remains in `lib.rs`,
`placement.rs` or `sizing.rs` of the integrated tree, and the check asserts
that. No K file of mine changed, so the kmutate results below still apply.

The integrated tree is built by the check. It installs the place group's
adapters (`place/check.sh build` with `GRID_STAGE`) and the lead's cells
owner with the coverage method (220 Lean approvals, 117 residual). It
applies the lead's placement patch, and the frame sets the auto-fit flags
and lends the placement to sizing. Grid passed 65 tests, including the
ignored ones, and block passed 181 with 4 ignored.

R9 for the seam: the check edits the integrated adapter three ways and
requires the grid suite to fail each time:

| Edit | Failing grid tests |
|---|---|
| Skip the lookup (`None`) | `an_interior_auto_fit_hole_retains_one_gutter`, `grid_auto_repeat_reserves_fill_tracks_and_collapses_fit_gutters` |
| Call it, return `Some(1)` | the same two, and `grid_style_edit_matches_a_fresh_solve_and_refusal_preserves_the_old_fragment` |
| Read `line + 1` | `grid_auto_repeat_reserves_fill_tracks_and_collapses_fit_gutters` |

The edge, sweep and trace drivers compile the adapter inside the stock
sources and feed coverage deltas that no placement produces. They lend
their own map through the same accessor ([lend.rs](oracle/lend.rs)). Their
answers are unchanged: the 91 edge rows per profile have the same hashes,
and the 64 traces and the 1,000,000 + 1,000,000 sweep agree in both
profiles.

One coverage decision stays in Rust: an absent line contributes zero
(`unwrap_or_default`). Sizing cannot borrow the placement arenas from its
own owner. [NOTES.md](NOTES.md) asks the lead for the form that would move
that into K.

## Third audit (laser 7ed7c602, compiler 91ed8193): G1', G7, G8

The verdict was REFUTED: G1' (an adapter that calls K and returns the
Rust answer passed), G7 (a wrong release answer on saturated flex
weights) and G8 (two accepted K faults). The `sizing.rs` row went to
partial while these were open. Every fix below is checked by
`./check.sh`; [evidence.json](evidence.json) records the run.

### Rerun under compiler 335a4d45 (Update 6)

I merged `origin/port/exact3` and reran the whole check from a clean clone
of the branch under compiler `335a4d4504ee`, Rust `fa6a2bcc0b30`. It passed
(exit 0). Every hash and count in [evidence.json](evidence.json) and this
response comes from that run:

* Lean: owner 393 approved and 154 residual; layout join 636 and 192.
* 104 K tests on each of native-o3, ASan/UBSan and Pilot (8 widths, 64
  axes with 3,885 progress calls, 32 private tests). Both Wasm builds
  replayed the 64 axes.
* Owner: 96 lifecycle rounds, 64 traces, 25 exported cases, allocation
  refusal. Edges: 91 rows in each profile. Rust fallback refused for all
  10 operations, plus the finalizer-only bypass, A1 and the altered owner.
* Sweep (generator `7dcfcb4c12eb`): 1,000,000 finalizer inputs (4,499,086
  tracks) and 1,000,000 axes (3,790,288 collects, 881,671 completed, 226,291
  with saturated factors) agree in release. Debug agrees too, with 563,327
  matching finalizer panics. Both altered-owner sweeps failed as required.
* 105 of 105 seeded mutations refused by their named test on all three
  arms.
* Grid 65 passed; block 181 passed with 4 ignored. The supplementary
  ignored block failure is the same on Rust and the overlay.

The first clean run of this round failed at the mutation stage with
`[LSR0102] unknown K function gd_sz_free_after`. The stage cuts
`private.lsrk` at each test, and the new helper sat in the previous test's
piece. Commit `1fcef788af` moved it below its test; the rerun above passed.

### G7. Saturated flex weights in release

E01 is now a vector in [edges.rs](oracle/edges.rs) with E03, E29 and E30,
in both build profiles. It failed before the fix in `ab0ce99c`. K now forms
the low 128 bits of each product (`gd_sz_product`) and compares them signed
(`gd_sz_signed_less`), which is what Rust release does with its wrapping
i128 products. In a debug build the adapter passes the checked flag. K then
reports each product, negation or weight sum that Rust's debug arithmetic
would refuse, and the adapter panics as Rust does.

Selected vectors no longer carry the claim. [sweep.rs](oracle/sweep.rs)
compares Rust with the adapter over K on **one million generated
`finalize_simple_tracks` inputs and one million generated `AxisSizing`
axes**, in release (`-O`, wrapping, against a release build of the crate's
dependencies) and again in debug (overflow checks on). A panic counts as a
result: both sides must panic, or both must answer the same values.

* Finalizer inputs: 1 to 8 tracks. About 22% of weights are `i128::MAX`
  and some are `i128::MIN`. The rest are near-limit values, negative values
  and values from random bit patterns. The inputs also cover fixed, fit and
  auto maxima, limits, collapsed rows, frozen flags, negative and extreme
  gaps, bases and clamps, indefinite bases and all seven alignments.
* Axes: generated column and implicit templates. Fr factors include 0, -1,
  2^20, beyond 2^20, 1e30, `f32::MAX`, NaN and infinity. Templates mix
  lengths, percentages, `minmax`, `fit-content` and `min-length`. Axes vary
  the first line, fit ranges (including empty and reversed ones), coverage
  deltas, gaps, bases, clamps, min-content passes, ratio minima and every
  alignment. Every collect is answered with a generated contribution:
  baselines, capped minima, fixed maxima and extreme sizes. One in sixteen
  is sent even when the need is None.
* Every step records the progress, inner size and cyclic flag. After Done
  the sweep compares `needs_definite_pass`, `track_span`, every area and
  `positioned_edge` on each line, plus `i64::MIN` and `i64::MAX`.

`Track::new` clamps a factor to [2^-20, 2^20] fr, so axis weights stay
below 2^63. A saturated product cannot arise in `AxisSizing` from a
style. The debug axis sweep records no overflow panic. Saturated and
negative weights reach K only through `finalize_simple_tracks` on
caller-built tracks, which the finalizer sweep generates.

### G1'. The check now fails when the adapter discards K's answer

[edge_check.py](oracle/edge_check.py) compiles a second K owner from the
same joined source with 13 output edits. Each edit flips the low bit of a
returned value (inner, base, start, frozen, area, edges, edge) or inverts a
returned flag (need, intrinsic, another). The real adapter, linked to that
owner, must return exactly the flipped answers on all 91 edge rows in both
profiles. An adapter that computes any answer in Rust, as A1 does, returns
the unflipped value and fails. The check also builds A1 itself (K called,
result discarded, Rust's body returned) and requires it to fail that
comparison while it still matches Rust. The sweep repeats the control: the
same million-input binary linked to the altered owner must stop at a
differing finalizer case and a differing axis case. I also ran the whole
check on a clean clone whose adapter is A1, built by the check's own
`discard_result`. It exited 1 after 35 s, at the first edge stage:

```text
AssertionError: debug: adapter discarded K output
```

### G8. Accepted K faults, and the rest of them

M2 (negative weight sum not clamped to 1 fr) and M4 (checked high-limb
product) are refused by K tests `negative_sum` and `saturated`, by the edge
vectors and by the release sweep, which stops on each. Both are rows of
[mutations.tsv](oracle/mutations.tsv). The check requires the named K test
to fail on all three arms.

I ran `kmutate` over every possible fault in each of the six files, not a
sample: 1,727 faults with seed 11. The command rejoins the copy and runs
the native K replay and the owner tests:

```sh
cd examples/exact3/layout/grid
for f in flex step owner spread groups axis; do
  kmutate sizing/$f.lsrk --root . --max 100000 --jobs 4 --seed 11 --timeout 300 \
    --run 'cd sizing && python3 oracle/mutate.py >/dev/null 2>&1 && python3 oracle/mutate.py owner >/dev/null 2>&1'
done
```

| File | Faults | Refused | Survived |
|---|---:|---:|---:|
| flex.lsrk | 179 | 171 | 8 |
| step.lsrk | 116 | 114 | 2 |
| owner.lsrk | 314 | 298 | 16 |
| spread.lsrk | 267 | 245 | 22 |
| groups.lsrk | 428 | 408 | 20 |
| axis.lsrk | 423 | 387 | 36 |

kmutate reports a line, not a column. I applied each surviving edit at each
position where its token occurs on the line (142 edits) and reran the
command on each.

* 44 were refused once applied at the exact position, or by the new owner
  test `words`, which reads every decoded track word back.
* 31 survived the K tests but stopped the Rust sweep. I exported the first
  differing sweep case of each (25 cases) as owner-level vectors in
  [cases.tsv](oracle/cases.tsv): the words the adapter exchanges with the K
  session and the stock Rust answer to every call.
  [cases.rs](oracle/cases.rs) replays them against the K owner with no Rust
  sizing present. All 31 faults now fail it; one of them loops, so it hangs
  rather than fails. The check re-exports the cases from Rust and requires
  the file to be unchanged.
* 1 more changed an answer that neither caught: an allocation refusal
  in a limit-stage scan. K test `scan_refusal` refuses it. An earlier
  sampled run (seed 7, 80 faults per file) had found 10 such faults:
  fit-range bounds, indefinite free space, the default release mode,
  beyond caps by stage, a spread entry without room, a zero share (two
  faults), the last target class and the empty-span guard. Their K tests
  in [private.lsrk](oracle/private.lsrk) were in place before the
  exhaustive run. Each of these faults is a row of `mutations.tsv`
  (105 rows). The check requires each row's named test to fail.
* 66 are the same program. Each has a reason in
  [mutation-survivors.tsv](mutation-survivors.tsv): dead initial values,
  prefix counters that are only compared, interchangeable phase
  constants, fraction denominators that the clamp raises to 1 fr,
  decoded fields that sizing never reads, and the earlier boundary
  equivalences. Several edits on one line share a row.

### Found while widening the sweep: empty and reversed contribution spans

Rust's `contribution` accepts an empty span (`2..2`) or a reversed one
(`3..2`) and files it in a length-0 group. K's owner refuses such a span,
and the adapter then panics. The grid never sends one. It calls
`contribution` only after `contribution_need` returns something other
than None, which is always None for an empty span, and placement spans
satisfy start < end. I recorded this as a contract limit in the README and
the coverage row instead of reproducing Rust's handling of malformed
ranges. The sweep sends both shapes to `contribution_need` and
`intrinsic_or_flexible`, which agree with Rust. It does not send them to
`contribution`. The owner tests check the refusal.

This limit is gone: K now files reversed spans as Rust does
([Moving what Rust still held](#moving-what-rust-still-held-compiler-3214567e)).

### Portability

`check.sh` takes `LASER`, `LASER_LEAN_CHECK`, `CARGO_TARGET_DIR`,
`LASER_CACHE_DIR` and `RUST_TREE` from the environment. No script in this
directory names a lane or an absolute path. `./check.sh build` needs no Rust tree. The committed K
(the six production files and `oracle/*.lsrk`) builds without Rust.
Generated test sources are made from committed vectors.
In the clean clone, with `RUST_TREE`, `LANE_ROOT` and `EXACT3_PIN` unset,
`./check.sh build` exited 0 with the same Lean counts (393/154, 636/192).
It left the clone unchanged.

## Earlier round (laser 513a16a2): G1 to G6

The audit confirmed both fractional-track tests and disputed sizing.rs.
The source row was lowered to partial at rung 2 while the findings were
open. The new [vectors](oracle/edges.rs) preceded the K changes.
[Evidence](evidence.json) records the current runs. The adapter replaces
only sizing.rs in the disposable integration tree.

### G1. Rust finalizer bypass

[The edge driver](oracle/edges.rs) clears a method mask before each
observed operation and requires the corresponding bit afterward.
[The probe](oracle/edge_check.py) sets that bit in a test copy of the
generated bindings after the native call returns successfully. It
compares the outputs to the original Rust functions in both profiles.
It observes init, step, need, intrinsic, contribute, another, area,
edges, edge and finish. A call to append or read cannot satisfy finish.

The control using the stock Rust module misses all ten methods. A second
control puts back Rust's Fraction, FindFr and finalize_simple_tracks
while retaining the K axis. Its release answers match Rust and only
finish is missing. Both controls run inside the check. I also ran the
whole check on a copy with the latter bypass installed as the candidate.
It exited 1 with the following output.

```text
AssertionError: debug: no completed K call for ['finish']
```

### G2. Successful Wasm compilation used to fail the check

The arena build used to require a LaserArena diagnostic. Both the
unmodified kernel with growing arenas and the older fixed-array replay
now have to compile with Lean and run all 64 traces in Node. The driver
refreshes its memory view across growth. This tests the Wasm sizing
kernel. The generated owner lifecycle and Rust adapter run natively.

The script uses the environment for the compiler, Lean checker, caches
and reference tree. Cargo runs offline and locked. Release LTO is
disabled for linking standalone oracle drivers. The signed request
now uses Slice[i64] directly. The archive's `./check.sh build` needs
neither Rust source nor a Git worktree.

### G3. Simple tracks and signed factors

Before the fix, F02 gave starts 0, 30, 45 in both builds. Rust gave
0, 45, 80. The synchronous path now counts every row for alignment and
gaps, while the resumable path still skips collapsed rows. The collapse
flag survives the edit. F03 raised a negative base from −100 to −10.
K now checks the signed high limb and expands only positive weights.
The base remains −100. A further mixed case exposed the unsigned
comparison during freezing. With a positive base and negative factor,
the first track must freeze and the bases must be 5 and 5. The old
result was 5 and 20.

[Debug](oracle/edges-debug.tsv) and [release](oracle/edges-release.tsv)
each contain 87 output rows including the three cases. The signed_simple
K test checks internal flags as well. The regression list removes each
of these corrections in a fresh joined source.

### G4. Stale join and evidence

The first rebuild after merging reproduced the audit's owner digest
beginning 8884e52f and the 153 and 191 residual counts. The new check
hashes both the exact owner input and the extended layout join. It
also verifies the compiler binary and owner source remain unchanged
throughout the run. The updated owner digest begins 15cd6088. The
extended join digest begins 8dd0217f. The current tool revisions,
commands and host counts are in [evidence.json](evidence.json).

Sizing has no private base copy. The lead's fields, number and text
files matched snapshot 006 byte for byte. The lead checks that snapshot
at grid scope. Both assigned Rust paths occur once across coverage files.

### G5. Accepted K mutations

* P1 changes the coalescing threshold. The exact_boundary test submits
  a repeated two-track span with axis count 4,096 and requires two
  nodes. The existing recent test exercises the 4,097 case.
* P2 takes another step when remaining space is zero. With a nonempty
  candidate list, zero must finish immediately while one unit starts
  a freeze pass. The zero_remaining test checks both statuses.
* The earlier audit's authored floor, baseline adjustment, field merges
  and inverted clamp mutations have dedicated checks. They examine the
  intermediate state before a later step can hide a wrong value.

The [regression list](oracle/mutations.tsv) requires the named K test to
fail for each change. A compiler failure alone cannot pass that check.
The [new sample](oracle/kmutate.tsv) records 40 faults per production
file with seed 5. Of 240, 230 were rejected immediately and none timed
out. The extra checks for eight survivors are listed below.

| Source line | Check |
|---|---|
| axis 239 | initial checks Around with zero rows and one row |
| flex 34 | initial checks the change and freezing flags |
| groups 110 | exact_boundary rejects a baseline whose end equals the prefix length |
| owner 86 | refusal.rs forces an allocation failure and checks that retry on the same draft fails |
| spread 44 | plan_state checks the preferred bit before scanning |
| spread 75 | plan_state checks all five maximum tags at stage 2 |
| spread 150 | plan_state checks the unit weight on a nonflexible target |
| spread 155 | plan_state requires refusal when the dirty list cannot grow |

The owner fault was reintroduced separately. The test failed on the
first contribution after restoring the allocator. The allocation wrapper
is linked only into this test. [Two equivalent changes](mutation-survivors.tsv)
remain from seed 5. Three earlier equivalences are retained with updated
line numbers.

### G6. Positioned line overflow

With first line 10 and gap 3, the old release adapter returned None for
i64::MIN and i64::MIN+9. Rust returned Some(3) for both start edges.
K now forms the wrapping difference before checking the sign and
selecting the last track. A separate checked mode reports overflow
to the adapter, which panics in debug. The probes also check gap 44,
the first nonoverflowing line, a negative origin, end edges and
i64::MAX. The direct wrap test rejects the old comparison. Both profiles
use the same K library with the checked flag supplied by the adapter.

## Scope of the claim

K owns the sizing draft, calculations, progress and queries. Rust still
supplies sibling track resolution, style and repeat, forwards the K
placement owner's coverage reply and holds the session handle. The row
is `partial`; [coverage.csv](coverage.csv) names the remainder. The arena index limits are described in [README.md](README.md).
The input is typed layout data. No text parser, serde conversion or
platform math function is involved. The supplemental ignored block
failure is recorded separately in [REPORT.md](REPORT.md).
