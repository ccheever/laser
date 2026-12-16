# Session commands handoff

The six assigned paths total 3,879 Rust lines. The command implementation
is partial. It cannot reach rung 3 at this pin.

| Highest rung | Paths | Rust lines | Status |
|---|---:|---:|---|
| 0 | 3 | 1,835 | Shared proxy, fixture and Notes walk support without full replay |
| 1 | 0 | 0 | |
| 2 | 3 | 2,044 | One partial source file and two replayed test files |
| 3 | 0 | 0 | |
| 4 | 0 | 0 | |

Rung 2 includes all 1,453 lines of cli.rs as a partial file. This
accounting does not imply 1,453 lines of logic have been replaced.
The 591 replayed test lines are notes_cli.rs and support/interfaces.rs.

## Changes on compiler 3214567e

No coverage row advanced. In cli.rs, K now folds pages of projected
turns, selects the first refusal and capability, indexes tickets, chooses
host difference or engine intersection, handles delivery verdicts and
assembles ordered diagnostic rows. It writes the rule titles, test
summaries and additional refusal messages. The generated inputs caught
an optimized no-op that changed a signaling NaN. The revised clock
matches the native reference by bits. Rust retains the live payloads,
JSON and callback invocation, so this row stays partial.

## Verification

* Both Lean targets approved 218 sites with 30 residual. The group has
  648 Rust vectors and 944 passing tests on each of optimized native,
  ASan/UBSan, Pilot and wasm32. The six-group build passes 947 on each.
* One million generated inputs per category passed for the seven
  original categories and eleven additional comparisons. The check
  rejected 136 of 138 sampled K mutations. Two were equivalent on this
  host. It rejected 43 skipped calls, 43 substituted binding results
  and 78 transcript changes.
* The two native builds matched on 253 Notes and 1,045 interface actions.
  In a separate continuation after the known failure, the final 36
  engine actions and their checks agreed.
* Each default exact-session run reported 432 passed, 11 failed and 73
  ignored. Each exact-session-host-engine run passed all 14 tests.
  Supplementary runs on each side gave 6 passed and 6 failed in Notes,
  24 passed and 2 failed in interfaces, 8 passed and 2 failed in isolated
  hourly hosts, and 2 passed and 1 failed in the selected web tests.
  These counts overlap the default run. No new failing test name appeared.
* The clock benchmark processed 200,000 walks per sample. Medians were
  5.50 ms in Rust, 17.10 ms through K and 5.58 ms for the Rust control.
  Median peak process memory was 2,362 KiB for Rust and 2,348 KiB for K.
  The shared-machine timings vary substantially. Shipping Rust remains.
* Repository checks passed, including 22 budget tests, issue formatting
  and LLP validation.

## What remains

1. The stock package has 11 failures across selection, authored test
   counts, a diagnostic fixture, Notes lookups, a launcher wait and
   record assertions. A stale unmounted lookup blocks later fault checks.
   The original tests and fixture remain unchanged.
2. Live generic driver callbacks, typed client requests and answers,
   Contract compilation, inspect publications, diagnostics and the JSON
   outcome are still Rust-owned. The compiler cannot store a callback
   field or a slice in the public outcome record. The next integration
   work needs shared result pools and checked callback slots. The group
   has requested the specific interfaces in NOTES.md.
3. Fixture-only panic and transport cases never invoke commands. The
   iOS simulator needed for the real device walk is unavailable on Linux.
4. The full session assembler rejects the checks group's stale
   vendor/contract/syntax/members/test_steps.lsrk. The lead also needs
   to register the commands renderer in oracle/suite.py.

See coverage.csv, README.md, BLOCKERS.md, research.md, evidence.json,
after.json, hosts.json, web.json, joined.json and bench.json in
examples/exact3/session/commands. All implementation and oracle changes
are confined to that group.
