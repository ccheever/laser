# Web shapes lane report

The experimental port has two complete source rows at rung 2, three
partial source rows at rung 2 and three replayed Rust test files. Keep
shipping Rust. The assigned eight rows cover 3,160 Rust lines.

| Highest rung | Status | Files | Rust lines |
|---|---|---:|---:|
| 0–1 | None | 0 | 0 |
| 2 | Complete source | 2 | 949 |
| 2 | Partial source | 3 | 1,520 |
| 2 | Replayed Rust tests | 3 | 691 |
| 3–4 | None | 0 | 0 |

## Shared plan and JSON on 3214567e

The five new operations read candidate chains, parse expression literals
and write records, nested groups and property signatures in K. They each
passed one million generated comparisons. The Rust capture passed 22
library cases and eight markup cases. K replay passed 4,583 tests on
each of three engines and 4,426 vectors on Wasm. Both targets have
1,779 of 2,676 Lean approvals. The check caught the empty adapter and
the early return for each of 56 operations. The mutation audit covered
710 edits with 670 direct refusals, 19 supplemental refusals and 21
documented equivalences. All 17 assigned cases passed the focused linked check. These include
543 returns from the five new operations. The full suite is in progress.

## Baked row projection on 3214567e

The row uses the plan crate's published Value reader, independently of
the JSON literal reader. One million comparisons against Rust passed,
including non-finite numbers, signed zero, escaped keys, options and
failed field lookups. The projection passed 194 tests on three K engines
and 192 vectors on Wasm. Both targets have 526 approvals and 218 residuals.
The bypass and wrong-result controls failed as expected. The 40 sampled
edits split into 32 direct and eight supplemental refusals.
See row/evidence.json and row/project.lsrk.tsv. All four assigned row
cases stop at admission. The extra post-specialization plan test in
row/linked.json called the K projection once and checked two keys and
a repeated Markdown source.

## Previous integration on 335a4d45 and Rust 1.100.1

The Rust capture passed 21 library cases including generated probes
and eight markup cases. The 23,536 logged calls produced 3,433 distinct
rows before adding the standalone edge fixtures. The 4,307 Rust vectors
match the committed bytes. Each of the 4,449 K checks passed on native
O3, ASan/UBSan and Pilot, including a replay with no Rust source
environment. Wasm matched all vectors. Both targets have 1,324 of
1,915 CheckIr sites approved by Lean, leaving 591 residual checks.

An empty bridge and an early return at each of 51 K operations were
detected. The three previously surviving factory edits failed at their
respective outputs. The joined unit replayed all 4,307 vectors and
checked 90 ratchets, 302 style IDs and 906 printer outcomes. The URL
and style bypasses were detected. The million-input run included
743,092 invalid UTF-8 slices. All three dependency probes passed.

All 17 assigned linked cases passed with 3,962 traced calls. The
original-body control passed Cargo and was rejected for zero K calls.
The web library passed 455 tests, with 117 ignored, and exercised every
operation in both complete files. The mutation audit accounted for 630 edits over
sixteen files. Replay rejected 595 and supplemental tests rejected
15. Twenty edits preserve the result. Eight files retain samples
from 91ed8193 under the updated compiler guidance.

## Integration

| Suite | Passed | Failed | Ignored | Failures reproduced on stock |
|---|---:|---:|---:|---:|
| exact-static-web | 1,041 | 43 | 250 | 43 |
| exact-web-routes-check | 86 | 5 | 21 | 5 |

Every assigned case passed in the unfiltered web run. Each failed
test matched stock by name, panic location and first diagnostic line.
The failures include missing playwright-core, publication and script
byte checks, bundle budgets, style syntax and route fixtures. Rung 3
requires both suites to pass. The reference and its fixtures are intact.

The complete check ran on the integration base b6a8643bd with K
335a4d45. The coordinator revised the sampling rule mid-run. I stopped
the old all-file mutation driver and ran the changed files separately.
That left a nonzero exit in the original check. The separate audit
passed. The final gate verified the assigned cases, all eleven linked
operations, stock-body control and mutation results, then exited 1 on
integration. See AUDIT-RESPONSE.md and oracle/failures/driver-335a4d45.txt.

The repository gate timed out at 60 seconds during the caps tests.
Each component passed separately, with seven budget categories,
22 cap tests, issue formatting, 328 LLP documents and 2,169 references,
zero errors and zero unchecked. See oracle/failures/*335a4d45.txt.

## Remaining ownership

K now drives the callback order, guarded expressions, slot and style
decisions and output of component_factories.rs and view-arms.rs.
External scopes and callbacks are forwarded by the host, which applies
the requested census changes. The Rust tests embedded in the factories
file stay Rust.

* shapes.rs still needs expression evaluation, runtime binding IDs,
  slot selection, list ancestry, owner and update projections. K handles
  children, Press arity, literal JSON, grouping and site order.
* markup-row.rs needs the source-mapped authored reader. Mixed ranges
  still need the original source identities. Rust retrieves the derive
  answer and retains syntax and parsed documents. K validates the list,
  finds the source and writes the key. K chooses cache hits and insertion points.
* markup.rs needs URL resolution at lines 232–233. Including binding
  and lowering requests, 57/297 lines are affected. K owns scheme
  admission and unambiguous relative links. General URL resolution still runs in Rust.

See BLOCKERS.md for line ranges and runnable probes, README.md for the
ABI and scaffolding, NOTES.md for lead requests and coverage.csv for
individual statuses.

## Current performance on 3214567e

On 400 baked rows K took 6.052 times the typed Rust time at the
median of nine pairs, with 3,424,256 versus 2,998,272 bytes of median
peak RSS. The ratio against Rust doing the same encoding round trip
was 1.225, with a broad second-to-eighth range of 0.562–6.993.
Declaration, view arm and factory ratios were 0.521, 1.111 and 2.953.
The comparisons do not justify adoption. See research.md for the pairs
and memory costs.

## Earlier performance on 335a4d45

The median paired time ratios for K divided by Rust were 1.533 for
declarations, 0.793 for view arms and 1.325 for factories. The second
through eighth order statistics were 1.208–2.073, 0.575–1.641 and
1.151–4.894. The matching RSS medians and raw pairs are in research.md,
baseline.json, arms400.json and factory400.json. Arm parity remains
unresolved and the declaration and factory intervals are above one.

For the nine library cases in one process, the median paired K/Rust
time ratio was 1.143 with a central range of 0.357–1.276. Peak RSS
medians were 109,182,976 bytes for K and 110,051,328 bytes for Rust.
See pages.json for the executable hashes and all nine pairs. The spread
does not establish parity. The brief excludes reviewers, installs,
pushes and changes to the Rust reference.

## Next work

Connect the plan and source-map owners requested in NOTES.md. Resolve
remaining URLs in K against the pinned Rust behavior. The web lead needs
a passing stock fixture environment before a new integration decision.
Keep Rust in production until the integrated comparison is resolved.
