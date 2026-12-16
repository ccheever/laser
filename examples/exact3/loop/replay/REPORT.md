# Hourly replay handoff

Experimental at Exact3 fa6a2bcc and Laser 3214567e. Shipping Rust stays.
The last local integration merge was 31a620780c. There is no independent
review because this lane prohibits it.

| Rung | Files | Pinned lines | Scope |
|---|---:|---:|---|
| 0 | 1 | 928 | replay_tests.rs reaches K in 10 of 11 cases |
| 1 | 0 | 0 | |
| 2 | 4 | 1,666 | Three partial source files and hourly_timings.rs replayed |
| 3 | 0 | 0 | No dependent |
| 4 | 0 | 0 | Coordinator only |

The [ledger](coverage.csv) covers all five files. The full group
command `bash check.sh` passed both before and after the changes.
Compare [the baseline](oracle/history/before-steer.json) with
[the new run](evidence.json). The full parent driver remains blocked.

## What moved

No row was raised. The three source files remain partial at rung 2.

* In timings.rs, K stages LoTiming records before overwriting raw slots,
  retains effective readings, matches both hosts, orders missing keys
  and formats writer, duration and location errors.
* In layout.rs, K resolves catalog membership and representative IDs,
  selects ordered compilation resources and finds the first duplicate
  private directory. Rust supplies external artifact answers and limits.
* In replay.rs, K publishes full and measured ranks, duration vectors,
  compilation totals and ordered writer IDs. It preserves NaN payloads
  when adding durations. The adapter follows the Rust build's overflow
  setting and publishes the recorded prefix before an unwind.
* Both assigned Rust test files match the pin. The prepared dispatch case is still uncredited.
  All 28 hourly_timings cases reach K.

## Verification

* Each native and wasm32 Lean build approved 1,508 sites with 1,114
  residual. The 88 distinct schedule and location calls and 97 extra
  examples passed on O3, ASan/UBSan and Pilot. Wasm checked 175 captured
  observations and 97 examples. Seven vendor files match snapshot 007.
* Capture passed 41/41, stock and overlay passed 39/39 each, and the
  [binding log](oracle/calls.tsv) records 38 original cases reaching K.
  The ABI contract passed. The harness detected 33 disabled entries and
  33 altered returns. These controls demonstrate use of the result on
  selected paths. They do not substitute a complete Rust body for each
  entry. Five policy overlay tests passed and disabling bounds failed.
* One million seeded inputs per entry passed for 13 native entries.
  The four debug and overflow combinations passed 49 float pairs each,
  including trace bits and work counts. The first [NaN mismatch](oracle/history/nan.log)
  is now covered. An initial reduced comparison linked an older scratch
  library. Cleaning the scratch package resolved the link error.
* The first full run after the edits stopped when git add could not
  create a fixture file. The isolated case passed and recovered exactly
  the three missing observations. [Failure and rerun](oracle/history/steer-fixture.log).
  The subsequent whole run passed against the original vectors.
* Twelve named runtime faults were refused. The 112 sampled mutations
  include 50 preserved from unchanged fragments. The initial tests
  refused 97, targeted checks refused 13 more and two were equivalent.
  See [research](research.md) for the guards and exact scope.
* Schedule, policy and replay passed the three-arm join probe for 89
  records and 503 fields. The full parent check stops at duplicate
  inventory rows. [Output](oracle/combined.log). The lead also needs
  to remove replay placeholders and stage additional base imports as
  described in [NOTES](NOTES.md).
* The first unindexed trial failed two repository fixtures. A later
  serial run lost a temporary git file. The isolated case and the
  two-thread run passed. See [unindexed output](oracle/unindexed.log)
  and [fixture output](oracle/history/fixture.log). The first repository
  check hit its time budget in reference validation. [Output](oracle/history/repo-check.log).

The latest repository check passed on retry in 54.92 seconds. It
checked seven budget categories, 22 caps tests, issue formatting,
337 LLP documents and 2,477 references. The first attempt timed out
during reference validation.

## Limits and next owner

There are zero real dependents in the 203-package workspace. The
prepared harness needs dispatch's commands_for and run_one and the
artifact test filter. Layout also needs artifact keys, workspace
directories and limits. Timings needs stable owners for borrowed results.
Exact schema diagnostics, remaining Rust formatting, concatenated loans
above the u32 limit and synchronous Rust visitors remain open. See
[the four reproducers](repro), [the interface](README.md) and the
lane BLOCKERS.md. The shared catalog also caps units at 65,535.
No root inventory or production code was changed.

The [updated 11 pairs](oracle/bench-steer.csv) measured serial64 at
33.92 µs median Rust and 61.96 µs K with the adapter. The median paired
ratio was 1.82 with a descriptive 95% bootstrap interval of 1.76–1.85.
Requested heap was 2,768 and 17,392 bytes, respectively. The measured
path includes packing. Shipping dispatch and kernel-only costs have
not been isolated. Keep Rust in production.
