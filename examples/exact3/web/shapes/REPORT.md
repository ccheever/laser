# Web shapes lane report

Experimental partial port on lane/web-g-shapes. Keep shipping Rust.
The eight assigned rows cover 3,160 Rust lines in [coverage](coverage.csv).

| Highest evidence | Files | Rust lines |
|---|---:|---:|
| Rung 0 | 0 | 0 |
| Rung 1 | 0 | 0 |
| Rung 2, partial source | 5 | 2,469 |
| Rung 2, replayed tests | 3 | 691 |
| Rungs 3 and 4 | 0 | 0 |

## Results

* Rust capture passed 17 assigned cases and five probes. It recorded
  20,946 calls, 1,017 distinct rows and 282 additional Rust boundary
  vectors. The 1,299 vectors and three misuse tests passed on native
  O3, ASan/UBSan and Pilot. No fuel exhaustion. Wasm passed 1,299
  vectors plus 72 status and boundary checks.
* Lean approved 892 of 1,385 sites on each target. The remaining 493
  keep their runtime checks. All 25 seeded K early returns and all
  25 bridge bypasses were detected. The sampled audit refused 366
  of 378 mutations. All 12 survivors have equivalence explanations
  in mutation-survivors.tsv.
* The joined build using chunks, bindings and shapes passed 90
  ratchet and 906 numeric style checks across 302 IDs. The latest
  linked library passed all 17 assigned cases, nine library and eight
  integration. See joined.json and focused.json.
* Full Cargo integration failed. Web passed 1,041 with 43 failed and
  250 ignored. The routes dependent passed 86 with five failed and 21
  ignored. All 48 failures reproduced in unmodified Rust with matching
  names, panic sites and first diagnostic lines after path normalization.
  Both full runs preceded the final K metrics and binding style changes.
  See evidence.json and oracle/failures. The updated focused run is
  separate and cannot establish rung 3.
* The declare400 repeat measured a median paired K/Rust ratio of 1.60
  [1.15, 2.48]. Median peak RSS was 3,014,656 bytes versus 2,899,968.
  There is no integrated speed or memory claim. See research.md,
  baseline.json and initial.json.

## Remaining owners

Shapes needs binding identities, leaf updates, candidate eligibility
and plan-lived maps. The HTML data sink must retain the Rust script
guard to satisfy the source audit. Factories need finite-expression
checks, scope and census state. View arms need the scoped key callback
and census publication. Markup needs binding evaluation and URL joins.
Row Markdown needs authored syntax, resource answers, deferred and baked
caches and activation state. See NOTES.md and BLOCKERS.md.

The stock failures include missing Playwright and Git inputs, recorded
payload and route expectations, source and byte ceilings and retired
syntax. The brief forbids installing browser dependencies, editing other
groups or updating test expectations. No reviewers were convened. No
push or adoption occurred.

## Repository checks

The aggregate npm gate timed out at 60 seconds during reference
checking, including after the last merge. The seven budget categories,
22 cap tests and issue formatting passed. The standalone final
reference check passed with 299 LLP documents, 1,980 references and
zero errors or unchecked references. The failure logs and the earlier
audit driver errors are preserved in oracle/failures.
