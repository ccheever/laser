# Session jobs

Branch `lane/session-g-jobs` owns five Rust paths with 1,554 lines.
The shared integrations are in 7656d6df72 for handles and 1d359e6ac4
for paint. 9a1f8b7376 updates the stock comparison and measurements.
No complete rows gained. Keep shipping Rust.

| Rung | Files | Rust lines |
|---|---:|---:|
| 0 | 1 | 186 |
| 1 | 0 | 0 |
| 2 | 4 | 1,368 |
| 3 and 4 | 0 | 0 |

* The worker registry imports Work, Wait.tell, Verifier and Worker.open.
  The 386-line source is partial. K owns admission, completion, wait
  rights, worker transitions and bounds. Rust still retains directory,
  stage and verdict payloads and projects work metadata and diagnostics.
* Paint imports SourcePath, Queue.design and Permit. The 355-line
  source is partial. The index now comes from Forma in K. The host
  retains typed edit conversion, valid_offer, manifest discovery
  and role projection. The Contract path selector takes an already
  decoded named path. It cannot read app.json on its own.
* Host operations still require clocks, filesystem, threads, channels,
  panic capture and locks. Large loans and aggregate tables still need
  a segmented representation. See BLOCKERS.md and jobs/NOTES.md.
* The 477-line handles and 150-line web tests retain replay status.
  The 186-line iOS test creates and deletes simulators outside the lane.

## Recorded comparisons

The group matched 68 stock rows. All 80 cases passed on optimized and
sanitized native, Pilot and Wasm. The generator compared one million
host names and one million offers, 1,000,000 Forma resolutions including
500,078 hits and 33,310 additional refused designs. The direct probe
caught 35 skipped exports and 35 changed returns. All 28 historical
faults failed. The four edited K files rejected 153 of 160 sampled
mutations. Seven equivalences are in mutation-survivors.tsv.

The lead's full joined and k-only checks stop in the checks vendor.
In scratch, jobs and shared build together on both targets. The lead's
custom Wasm stack conflicts with arena imports. With the default linker,
80 jobs and 48 shared cases passed on each arm.

Seven pairs of one million host component checks gave K/Rust from
0.286 to 0.443 with median 0.345. Rust/Rust ranged from 0.789 to 1.336.
Peak RSS was 2,588,672 bytes in K and 2,572,288 in Rust. No integrated
parity claim. The lane brief prohibits reviewers.

## Integration results

The final jobs/check.sh returned zero for matched stock results and
all controls. jobs/evidence.json records rung3.passed as false.
It contains the failure output and test names. See scratch/all3.log
and scratch/target/{stock,linked}-*.log for raw results.

| Suite | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-session, each arm | 432 | 11 | 76 |
| exact-session-verify, each arm | 114 | 6 | 16 |
| handles_web hourly, each arm | 1 | 0 | 0 |

The six default jobs cases passed on each arm. Both failure sets
matched exactly. The two runtime probes matched the Rust answers.
Each of the 34 live bindings rejected both a skip and a changed
return, 68 of 68. A hidden substitution of a correct stock answer
was not injected per internal helper. The generated parser cases
use the default vocabulary. Deep and very large inputs are unresolved.

Lean approved 159 sites with 126 residual sites per target. The lead
join remains blocked outside this group. The 455.678 s stock and
767.618 s linked Cargo session commands include build time. They do
not establish integrated performance or memory parity.

## Repository gate

The final npm run check passed in 32.49 seconds, including 22 budget
tests and 2,475 references in 337 LLP documents with no errors and
no unchecked references. Earlier attempts reached the 60-second
limit. The lane log retains both failures and the successful retry.
