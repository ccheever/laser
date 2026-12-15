# Grid sizing audit response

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
supplies sibling track resolution, style, repeat and coverage and holds
the session handle. The arena index limits are described in [README.md](README.md).
The input is typed layout data. No text parser, serde conversion or
platform math function is involved. The supplemental ignored block
failure is recorded separately in [REPORT.md](REPORT.md).
