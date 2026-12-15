# Response to the independent columns audit

The review of 57ddbe47c found two wrong answers and a missing test.
I marked cut.rs and intrinsic.rs partial in bb91e7d89, committed the
regressions in eae389a78, then changed the solver in 798ec3ec7.
The independent recheck belongs to the coordinator.

## 1. Earlier sibling pushed across the cut

The reconstructed 300 by 200 px case puts a nested column at 201..280
and pulls the following child back with a −270 px margin. The second
cut starts at 20, stops at 201 and ends at 220. The resumed ordinal
classifies the nested child as earlier even though its top equals the
stop. The nested container includes a 1 px child so it has content.
Before the fix, K returned a fragment and Rust refused with
`a nested multi-column container across a column boundary`.

In [pieces.lsrk](pieces.lsrk), lc_check_sides checks the pushed crossing
before skipping an earlier child. The other side checks still exclude
earlier siblings. Rust defines later only for non-absolute children,
so absolute children stay outside this check.

* [earlier_and_pushed_top_eq_stop](oracle/cases.rs) runs through both
  factories. Its frame vectors also run in the three K builds.
* [test_lc_pushed_before_resume](oracle/transitions.lsrk) isolates
  equality at the stop, the end and one unit past it, avoidance and
  forced breaks. The earlier_pushed seed reinstates the old skip.

## 2. Absent intrinsic width with a nonzero payload

Before the fix the ABI call with lower 640, upper 1280, two columns,
preferred false and payload 5000 returned (1280, 10000). Rust ignores
the absent width and returns (1280, 2560).
[intrinsic.lsrk](intrinsic.lsrk) now applies width to both endpoints
only when it is present. The present case returns (640, 10000).
[absent_width_ignores_payload](oracle/protocol.rs) calls the ABI.
[test_lc_absent_width](oracle/transitions.lsrk) runs both cases directly
in K. The unspecified_width seed restores the old maximum calculation.

## 3. First line skipped by the pre-scan

The scan was correct. The review's m6 edit started it at line 1.
With the added [balanced_first_line_includes_padding](oracle/cases.rs),
that edit refused with `column break before the first paragraph line`.
Rust and unmodified K produce a 19200 by 4865 root and child heights
4865, 960 and 960. The test uses a single line with 60 px of padding.

[test_lc_first_line](oracle/transitions.lsrk) checks the first line's
height including its offset. It also checks the candidate's appeal
with a resume at that line and one unit after it. The first_line seed
applies m6 to the pre-scan only. All three new [seeds](oracle/seeds.py)
require an actual test failure in the three-arm runner.

## Additional observations

* The [bypass check](oracle/bypass.py) runs the same callers against
  stock Rust and the adapter before disabling one entry at a time.
  Each edited driver must build and lose at least one passing test.
  The three public functions, both frame step implementations and
  Bridge cleanup are covered. [Cancellation](oracle/cancel.rs) at each
  yield leaves no fragments after retirement on either baseline and
  detects a skipped Drop.
* [watch.rs](oracle/watch.rs) records the external positioned request,
  fragment reply and inset inputs. [Replay](oracle/replay.lsrk) verifies
  the requested node, consumes the external reply and checks subsequent
  work and placements. The early success at the first request is gone.
  Block's PositionedBox service still executes in Rust in native runs.
* [snapshot.rs](oracle/adapter/snapshot.rs) now checks the record key
  and graph membership before borrowing the old content. The graph's
  public insertion API already enforces both invariants. K decides
  reuse from the geometry, old node, continuation and children.
* The [codec comparison](oracle/codec.rs) compares decoded fields and
  canonical encodings with upstream Resume. It checks generated inputs
  and refusals separately. No serializer derive supplies the answer.
* The original review rejected m1–m5, m7 and m9. Its m8 edit changes
  wrapping addition to checked addition in lc_flow_band. The reachable
  column index and nonnegative i32 extra cannot overflow u32. See
  [survivors](mutation-survivors.tsv) for that bound and the separate
  [kmutate sample](mutation-results.tsv) for each implementation file.

## Verification

The full [check](check.sh) passed from an archive of 39834a954 on Linux
x86-64 at compiler 2f0700f0. It also built the owner with RUST_TREE unset.
The [evidence](evidence.json) records 289 tests in each K build, all 24
independent seeds rejected and 55 of 55 substituted diagnostics detected.
The crossing, absent-width and first-line seeds failed two, one and two
tests respectively. All six bypasses failed at runtime. Stock and native
observers produced identical bytes over 182,026 steps.
The original columns suite passed all 22 tests. The default block suite
passed 181 and ignored four. One supplemental ignored case still fails
identically on both trees, as documented in [REPORT.md](REPORT.md).

The new sweep sampled 608 edits across all 16 implementation files.
Of these, 603 produced nonzero exits, including compile failures, and
none timed out. I reapplied the five survivors with the extended frame
vectors. All five remained equivalent on inspection. Each edit has an
[explanation](mutation-survivors.tsv) and a [replay row](oracle/retrials.tsv).
The original review's m8 is additional to the five.
