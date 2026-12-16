# Session origin results

The full origin comparison passed on Laser 3214567e.
Stock and linked tests share failures. The differential check requires the same failures
by name, multiplicity and counts. The clean integration gate remains red.
See examples/exact3/session/origin/evidence.json for the outputs.
The audit follow-up reproduced the provider mismatch, caught an
unfinished-exponent error in the first paged implementation, and
repaired both. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) gives the checks
for each finding and [BLOCKERS.md](BLOCKERS.md) records the failures.

| Highest evidence | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 1 | 16 | 3,714 | 16 replayed test modules |
| 2 | 2 | 1,130 | Both production modules partial |
| 3 | 0 | 0 | Integration blocked |
| Total | 18 | 4,844 | No complete production file |

One of the 74 passing Rust cases lives in origin.rs. Of the 73 in the
16 test files, 72 reached K. Four of those required explicit replay of
captured children with the same expected failure. In closed.rs
the remaining case calls the CLI directly. Its five Ended inputs
now run through a K formatter in the oracle. K groups the edits,
selects the plural and formats the timeout. The comparison checks
every message in order. The commands group owns the
production CLI formatter.
The test rows stay at rung 1 because the full libtest programs do
not run under all three K builds. The source rows claim differential
results only for the K subset, with 783 lines of group K.

## Checks

* Both Lean targets approved 145 of 234 sites, with 89 residual.
  The carriers, transport and origin join approved 420 with 296 residual
  on each target. All 49 shared record exercises passed on the three
  arms, Wasm and Rust ABI. The full 17-group join stops at a vendored
  contract file outside origin. See oracle/joined-all.json.
* All 100 cases passed optimized, sanitizer, Pilot and wasm32.
  Inputs included 75 private rows, 32 drain rows and four guard rows.
  The linked Rust probes matched the stock rows. One million generated
  paths passed normalization and paged root comparison. Both the whole
  and paged readers matched the one-million-document differential.
  The large stream crossed 4 GiB in a single string and found the final
  ID. Two million host values agreed, including 647,390 writers.
* All 33 named faults and the binding checks passed. All 29 omissions
  and 29 substituted answers were detected in both standalone and
  linked probes. Returning Rust's answer after K masked a changed
  identity result in the real session test, which the gate rejects.
  Five live observer bypasses and one data-directory bypass failed
  as intended.
* The final sample across ten files rejected 114 of 120 faults.
  Six equivalent changes are explained in mutation-survivors.tsv.
  A second hash check retained all ten results.
* Both registered observer runs gave the same five outcomes, including
  two publications at clean close. All 73 ordinary origin cases and
  the single ignored hourly case passed on both sides.
* Exact-session passed 248, failed 195 and ignored 76 per control.
  Exact-session-host-engine passed 14 of 14. Exact-engine-js-carrier
  passed 9 and failed 45. No failure names were unique to either side.
* The repository check passed in 24.24 seconds. All 22 cap tests,
  the issue format and 2,475 references across 337 LLP documents passed.
* The isolated check passed with a fresh cache and RUST_TREE pointing
  at an absent tree.
* Eleven alternating batches of one million drain tests had medians
  of 1,130,083 ns for Rust and 1,008,167 ns for K. Under shared load
  the slowest K batch took over ten times the fastest. The allocator
  measurement counted 42,187,500 bytes on Rust errors and zero in
  the K boolean predicate. This excludes live error construction and
  worker memory. No parity or memory advantage is claimed.

## Changes in origin.rs

K records now own directory traversal, the selected JSON fields
and the result of parsing and validating an identity. The K launch
pump chooses how to handle early failures. The fixed restart text
comes from K at build time. Rust no longer caches the string.
After the transport update K also chooses destination resolution,
paged component comparison and the canonical-root retry.

## Changes in observed.rs

A K record moves a callback token from startup to the writer door.
K consumes each startup refusal and each observation once. The
generator compared one million starts and two reads on each of
281,250 admitted doors. Rust retains the captured FnOnce and the writer.

## Remaining work

A full replacement needs callable K compiler, engine, partition and
resident providers. Rust owns the live compiled collection, engine, writer
and registered closure payloads. The host still allocates the file, decoded ID and result. OS paths and other
unrelated diagnostics still use single loans. The adapter categorizes
Op variants, supplies the constant edit tag, dispatches OS requests
and converts typed refusals.
The unfiltered suites require writable /tmp fixtures, lease inspection,
the pinned JS tools and a workspace runner. See BLOCKERS.md for the
compiler reduction, host diagnostics and test limitations.
