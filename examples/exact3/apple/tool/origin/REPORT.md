# Apple tool origin report

This is a partial experimental port. Keep the shipping Rust path. All
nine assigned files have rows in coverage.csv and individual limitations
in BLOCKERS.md. No shared layouts, upstream tests or Rust sources changed.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 0 | 0 | |
| 1 | 6 | 3,459 | Partial tests and helpers |
| 2 | 3 | 878 | Partial implementation |
| 3 or 4 | 0 | 0 | No adoption or review claim |
| Total | 9 | 4,337 | |

## Reproduction and results

Use the origin group's check.sh from the sourced lane environment.
The captured run split the focused and broad stages. After wiring the
published Contract span helper and eight additional K queries, the
linked arms ran again against the same stock control logs. The collector
checked the raw counts, failure names and traces and returned nonzero.
The ordinary entry runs the stages serially and reports any broad failure.
The compiler reported 3214567e and Rust 1.100.1 at Exact3 fa6a2bcc.
See evidence.json for full pins, commands and results.

* The lead inventory verified 274 paths and 117,666 lines. The nine local
  rows also match the reference line counts and all listed paths exist.
* All 342 differential rows and eight state tests passed on all three
  native arms and on Wasm. Lean approved 356/452 standalone, 7,600/12,405
  joined and 2,117/2,213 in the Wasm test image.
* Four queries passed a million seeded inputs each. The bounded sweep
  rejected all 17 mutations. Each of the 29 public K entries had a
  separate fault rejected. The ROM edit was rejected too.
* Both standalone and joined adapters passed 48 library tests, four
  account integration tests and one focused CLI test. Six library and
  two integration cases were ignored. These runs overlap the broad
  results. The supplemental paired fixture matched 342 rows and 36
  archive outcomes, including four errors. A recorded Cargo completion
  confines the archive check to the request and reply boundary.
* All 16 Rust bypasses removed the expected K call while preserving the
  original test result. The observer detected 42 deleted trace keys.
* The complete exact-cli table passed 44/44 on each arm. The final
  linked table logged 66 K calls. The library ran 467 tests per arm
  including 43 ignored. Both passed 422 and failed two with exit 101.
  The linked library logged 1,092 K calls. The excluded process test
  attempts to signal PID 1, outside the lane's process authority.

## Failures and corrections

The two broad failures remain in broad.json and evidence.json. The first
comes from prebuilt_tests.rs:261 in the image source stamp test. Git
returned `fatal: not a git repository (or any of the parent directories): .git`.
The disposable pin has no Git directory. The same unmodified assertion
passed separately on both arms with an empty index under scratch and the
pin as work tree. See stamp.json. The second comes from
ratchets_tests.rs:119 in the proxy test. The unchanged diagnostic was
`Swift has 23066 lines, ceiling 23000; reduce its source`.

Early CLI table runs passed 40 and failed four per arm with
`path must be shorter than SUN_LEN`. The shorter absolute target path
also failed because the bind uses a staging directory. The test runner
now names the same scratch target relative to the CLI directory.
long-temp.json retains the failed outputs.

The initial account fixture gave `341/344 passed` with
`FAIL test_origin_lacking_292`, `FAIL test_origin_account_message_293`
and `FAIL test_origin_account_message_295`. Reading the real field
policy predicate corrected the input. The first fault run missed
manifest status, an asset key, the entitlement terminal stage and the
Swift extension boundary. A malformed scalar mutation looped until the
lane stopped its own process. New refusal and order cases exposed them.
The former range comparison survivor recomputed an identical endpoint
on equality. It was removed along with the local helper. The negative
overlay initially reported `E0425` for `collection` and `timer`.
Destructuring the original tuple in that overlay fixed the harness.
The query extractor's `ValueError: substring not found` was a missing
preceding newline on the first function and was fixed at the boundary.

## Repository gate

Both runs of `npm run check` returned 1 with
`Gate exceeded its 60-second budget.` at 60.01 seconds. The first
reported `LLP references and metadata: spawnSync python3 ETIMEDOUT`.
The second ran out of time during the caps tests and timed out in the
remaining two stages. All seven budgets passed. The first run passed
22 caps tests and the issue format check. Running `python3 -B ref-check`
separately reported 337 LLP documents and 2,475 references in 74,477
files, zero errors and zero unchecked references. The combined gate
remains over budget on the shared machine.

## Decision and handoff

The measured median paired K/Rust elapsed ratios were 1.55 for
transport, 5.23 for record construction and 1.68 in the reservation
experiment. Requested Rust heap bytes for one record were 373 on
stock, 506 through the adapter and 245 with reservation. The experiment
does not demonstrate integrated parity. See research.md and the raw CSVs.

The remaining work requires a live Contract and product job with shared
ownership, host completion and cleanup, and a permitted SDK and Simulator
worker for eight ignored cases. The original Swift ratchet also blocks
the full suite. NOTES.md describes the lead handoff. No review panel
or independent review ran under the lane's no-reviewer rule.
