# Design rows lane handoff

The assignment covers only control_roles.rs, theme/inherit.rs and
theme/rows.rs. The first two are complete. The last is partial pending
the callable design generation and bound sink. K owns grouping, place
storage, type and file requests, reachability, lazy before selection
and ordered failures. Rust still retains live capture payloads, drives
provider calls and implements the quiet sink. See NOTES.md for the
integration contract and BLOCKERS.md for the outstanding dependencies.

| Highest evidence rung | Files | Assigned Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 complete | 2 | 1,126 |
| 3 partial | 1 | 1,211 |
| 4 | 0 | 0 |

All 2,337 assigned physical lines are accounted for. A partial file's
line count describes its full size. The replaced share is unmeasured. The parent
projection adds one final empty line to each path, totaling 2,340.
The group ledger passed membership, kind, path and size checks.

## Passing checks

* The standalone build approved 1,669 of 2,570 sites with Lean. Runtime
  checks remain at 901 sites. The joined 298-file build approved
  16,298 of 26,090 sites.
* The private reference run passed 111 cases including the harvest and
  supplemental test. It captured 614 Rust answer records including
  projections from all nine tests embedded in these files.
* Native optimized, ASan/UBSan and Pilot agreed on 630/630. Node passed
  626/626 Wasm exports. All 32 deliberate faults failed the corresponding
  test on each of the three engines.
* kmutate refused 55 of 56 sampled changes. The remaining diagnostic
  capacity check is redundant. See mutation-survivors.tsv for its proof.
* The group overlay passed 205 contract-lower and 25 exact-core-eval
  stock tests. The supplemental retained query matched the original
  output. See evidence.json for completed bindings and command lines.
* The joined overlay passed 205 lower and 177 exact-engine-origin stock
  tests. These counts overlap the standalone check. Running the ignored
  cases separately on that same library passed all three operand limits
  and both origin model tests, including 200 generated sessions.
* The repository check passed the budget, 22 regression tests, issue
  format and reference validation. The three vendor files match their
  source snapshots byte for byte.
* Median elapsed times per 200,000 plain places were 2.446 ms Rust and
  2.904 ms K over seven paired batches. Combined child peak RSS was
  118,280 KiB. No full-lowering speed claim.

## Open checks and recovered failures

The optional joined parent runner returned 1 after the passing dependent
suite with `dependent did not reach locale modules ['intersect']`.
It observed frames, live_time, media and strings. Later parent CLI,
termination and probe stages did not run. The trace requirement is intact.
See joined.json. The two ignored suites above ran directly with
CARGO_PROFILE_DEV_DEBUG=0, the parent cl_ffi RUSTFLAGS and RUSTDOCFLAGS,
and ORIGIN_MODEL_SEED=1245 in the joined scratch tree.

    cargo test --offline --locked -p contract-lower --test operand_limits -- --ignored --test-threads=1
    cargo test --offline --locked -p exact-engine-origin --test origin_model -- --ignored --test-threads=1

The parent coverage audit returned
`AssertionError: contract/lower/src/termination.rs` at inventory.py:41.
The manifest marks term done while its own ledger reports partial.
Neither shared file is in this assignment.

The styles installer initially stopped at
`assert 'omitted_styles' not in text`. Normalizing two empty map
constructors in the scratch template allowed it to run. The earlier
463/467 replay, 282/283 storage probe, stale timestamp drift,
mutation harness error, compiler diagnostics and fixes are recorded in
research.md and BLOCKERS.md. No shipping Rust or compiler files changed.
