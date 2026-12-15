# Response to the independent Forma edit audit

The audit examined five source modules and five integration test files.
All ten paths remain partial. The five numbered mutations below are now
permanent entries in oracle/verify.py. Each must fail a named Laser test.
A compiler or linker failure does not count as a rejection.

## F1. Comment indentation after the last parameter

oracle/param_vectors.rs parses Card and removes its only parameter using
the Rust implementation. Comments with one and two spaces survive.
Comments with three and four spaces belong to the deleted section. The
equality case rejects m2. See the last four records of oracle/params.jsonl.

## F2. Border side priority

oracle/small.rs checks both operand orders of border-left-bottom against
border-bottom, a conflicting left-only comparison, and other compound
directions. The fixed records in oracle/small.tsv reject m4. Every sixteenth
pair in the generated sweep draws two sides and a single-side comparator.
With the fixed records omitted, a separate run of that sweep against m4
failed on border-left-bottom versus border-bottom. K returned 0 and Rust
returned 1. The original library passed the full million comparisons.

## F3. A colon after a state name

The last six records of oracle/state.jsonl exercise the Rust edit body on
projected attributes. oracle/collect.py extracts the body after style
lookup and before formatting. The probe supplies typed test spans to
isolate the edit even for source forms the parser can normalize. These
records establish edit behavior only. Both :hover: and :hover lose the
empty block header on unset. The colon case rejects m12. Direct guards
also reject a different state, a short name and a blank line.

## F4. Indentation and closing parentheses

The same projection probe sets hover/color after inline and nested active
rows. The first gets three spaces, the second four. The first rejects
m11. In a state value the tab before a closing parenthesis returns -5
and a space permits replacement. The tab rejects m13. The non-state
range vectors also admit a tab.

## F5. Cold Cargo build and the timing assertion

The K-only replay runs first. The group run now finishes its own capture,
sweeps, directed faults, linked probe controls and assigned cases before
the full package and dependent builds. Use ./check.sh --group for just
that comparison. The default still runs the full stock, adapted and
combined commands with the original budgets. Cargo reuses its staged
target directory when CARGO_TARGET_DIR is retained. A cold build of
the workspace remains expensive.

oracle/collect.py records the capture exit and test outcomes, including
panic excerpts. A failed Rust test no longer aborts the subsequent
comparisons. The harness compares assigned results to capture and checks
the roster against a separate stock Forma run, so early termination of
the full package binary cannot erase a test. The timing assertion is
unchanged. oracle/suites.py tests classification with passing, failing,
missing and duplicated outcomes, including the audit's timing case.

## F6. Distinguish regressions from the stock baseline

The default check distinguishes success (0), discrepancies or harness
errors (1), and reproduced baseline failures (2). An error takes priority
over a later baseline result. Each comparison uses the multiset of names
and statuses. Integration comparisons also check runner exits and failing
targets. evidence.json and oracle/trace.json keep baseline_failures separate
from failed_steps. The mutation retry updates the current count and clears
resolved audit failures while retaining the attempt history.

## Other review observations

* The out-of-range column discrepancy reproduced before the fix. On
  x=1 with zero-based key 4 and value [3,3), Rust returned [3,3) and
  K returned -4. rows.lsrk now clamps the key to the byte length, as
  both Rust functions do. The adjacent [2,3) still returns -4. The
  directed clamp fault must fail.
* The new cli_edit_plan owns file selection and an ordered work list in
  a typed K arena. It schedules placed rows, named edits and restores and
  defers a missing target until after edit errors. The linked probes use
  Rust plan on a restore, a missing file and a mixed edit. Skipping the
  binding changes the answer. Rust still owns the operation payloads,
  formatting, compile approval and publication.
* Coverage now attributes expression tags, numeric display, JSON decoding
  and the uncombined design parser to Rust. No row claims a full parser
  or a full test replay. All four vendored base files match snapshot 006.
* Fallible packet writers now propagate invalid-input and capacity statuses.
  oracle/wire_sweep.rs forces a short-buffer retry, -2, -3, invalid lengths,
  an ABI error and an oversized hint. The u32 ABI cannot represent a single
  loan over 4 GiB. Infallible Rust callers still require valid private
  projections and sufficient memory. No equivalence is claimed for such
  oversized inputs or allocation failure.

## Verification scope

The detached group initially failed when the design check looked for a
sibling base checkout. oracle/base.json now carries the published hashes
for detached builds. An export of this directory alone passed 379 group
and 64 provider cases across native, sanitized native, Pilot and Wasm
with the Rust tree, lane variables and prior caches unavailable.

The default run rejected 27 directed faults and 212 of the 216 fresh
seed-6 samples. Each of the 18 implementation files had 12 changes.
The four equivalent changes are identified by file, line, original
operator and replacement in mutation-survivors.tsv. No unexplained
survivor remains. oracle/mutations.tsv records each tested source line.
The sample cannot establish exhaustive branch coverage.

The directed tests run just the relevant section of the replay.
The following counts come from evidence.json.

| Fault | Passed after mutation | Failed after mutation |
|---|---:|---:|
| plan | 1 | 1 |
| m2 | 34 | 1 |
| m4 | 59 | 3 |
| m11 | 38 | 1 |
| m12 | 37 | 2 |
| m13 | 38 | 1 |
| clamp | 61 | 1 |

The full default check exited 2 after 21 minutes 48 seconds with warm
caches. All 82 assigned cases passed with the linked group and again
under individual tracing. Of those, 78 reached a K binding and 76 called
the new planner. Stock, group-linked and combined runs each reported
1,813 passes, 82 failures and one ignored test for the package and
dependent. Their named statuses and failed targets matched. All three
separate Forma runs reported 409 passes and the same two failures.
Both evidence files have empty failed_steps. The underlying package
gate remains red and the coverage rows remain partial.
