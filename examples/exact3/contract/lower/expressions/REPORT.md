# Contract lowering expressions

The group has one complete source, one replayed Rust test file and five
partial sources. The whole group has not reached rung 3. This report uses
the brief's physical line counts. The lead's inventory adds one trailing
empty segment per file.

| Rung | Files | Rust lines | Evidence boundary |
|---|---:|---:|---|
| 3 | 2 | 172 | Shape declaration and the unmodified full-width suite |
| 2 | 3 | 2,185 | Differential slices of expression, statement and static data lowering |
| 1 | 2 | 585 | Assertion scheduling and tagged enum helpers |
| Total | 7 | 2,942 | No unstarted paths |

## Verification

* The full check used the two pins, host, flags and command lines in
  evidence.json. The release library has 1,464 Lean approvals and 722
  residual checks. The separate joined release build used 255 files and
  certified 13,808 of 22,486 sites. The lead's inventory accepted all
  seven paths.
* 244 stock vectors cover 144 command selections, 54 code bodies,
  12 shape schedules, 12 status selections, nine constants, nine decode
  errors and four picture checks. All 51 tests passed on native O3,
  ASan/UBSan and Pilot, and all 51 passed on Wasm.
* A further 1,000,000 seeded native comparisons with the stock value
  decoder matched on 399,236 successes and 600,764 refusals.
* Ten targeted faults caused test failures. All 32 sampled kmutate faults
  were rejected, four per implementation file. This sample does not
  establish exhaustive mutation coverage.
* The adapted stock test suites passed 205 ordinary contract-lower cases,
  all three separately invoked ignored operand limits and 25 cases in
  exact-core-eval. All used runtime K calls. The adapted example
  matched the 244 lines of the stock capture. 16 skipped-call
  probes were detected. For `cl_expr_budget`, `cl_expr_coerce_id`, `cl_expr_status`, `cl_expressions_arguments`, the trace was the only indication of a skipped call.
  The example still returned the original output for those calls.
* npm run check passed including the 22 regression checks. See research.md
  for earlier failures, empty final TSV columns and weak evidence.
* Seven paired samples over 100,000 playSound calls gave medians of
  6.25 ms for Rust and 91.71 ms for the K bridge in the last run. Median
  process peak RSS was 2,211,840 and 2,457,600 bytes respectively.

## Open work

Entry has no live lowering job wired to the K builder. In expr.rs the
general typed visitor still needs checked name resolution, sharing,
routes, text and design services. static_data.rs still crosses Rust type
projection and builder publication, including error precedence on malformed
records. stmts.rs retains the Rust action, site and origin visitor.
tagged_enums.rs needs the match_view and typed binding producers.
asserts.rs still uses the Rust temporary job, shared functions, locale
bake and plan finish. BLOCKERS.md details the exact missing calls and
NOTES.md describes the borrowed interfaces for the lead. No compiler,
Rust reference, shared layout or other group's files were edited.
