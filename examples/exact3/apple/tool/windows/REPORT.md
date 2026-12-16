# Apple tool windows results

The two production files and two unit-test files reached rung 2.
Stock Rust and the K adapter both exceed the shared Swift source ceiling.
The live Swift simulator checks were not run.

| Highest rung | Rust files | Physical lines | Scope |
| --- | ---: | ---: | --- |
| 3 | 0 | 0 | Blocked by the stock library check |
| 2 | 4 | 1,290 | Two complete sources (820 lines) and two replayed test files (470 lines) |
| 1 | 0 | 0 | No build-only rows |
| 0 | 4 | 3,963 | Motion and scroll product tests with live simulator cases, including both motion helpers |
| Total | 8 | 5,253 | All assigned rows |

## Evidence

- The native archive has 659 Lean approvals and 472 residual checks.
  The combined 212-source archive has 6,593 approvals and 4,146 residuals.
- The Rust harness collected 681 observations. The 420 different calls
  and six private checks passed under optimized native, ASan/UBSan,
  Pilot and Wasm. Both generated comparisons passed a million inputs.
- Each of the 16 runtime entries was called and individually bypassed.
  The trace recorded 1,223 calls to the selected entry points. Eight
  provider completions matched, including ordered refresh refusals.
- The nine-file sweep refused 352 out of 354 seeded changes. Two
  equivalent changes are explained in mutation-survivors.tsv.
- All eight assigned unit tests passed on both sides. All 128 active
  exact-macos tests passed in 14 suites on both sides, with 77 ignored.
  The active motion and scroll suites passed four and two tests respectively.
  The separately selected scroll P9 gate passed on both builds.
  Both extra compile-only checks passed. They build the motion fixture,
  the production scroll fixture and its negative control. No simulator ran.
- On each side the library passed 423 tests, failed one, ignored 43
  and filtered one. The only failing assertion is the stock Swift ratchet.
- The effect writer used 4,096 bytes of output capacity per implementation.
  Across nine pairs the median K/Rust time ratio was 2.40. The measurements
  cover emission alone. See benchmark.json and research.md.

The repository gate passed all four checks, including 22 budget tests
and 2,373 references across 66,389 tracked files. The raw evidence
comes from the verification, stock, trace, linked and host-only stages
run separately in scratch. The default checker runs these stages together
and returns failure for the library ratchet.

## Open items

The library fixture reports “Swift has 23066 lines, ceiling 23000; reduce
its source”. Changing the original ledger or Swift product is outside
this group. The lead excludes the PID 1 signal case. The ignored motion
probe needs a simulator, and the scroll probe needs an iOS 26 or later
simulator. No device lease was assigned. Both motion helper files contain
Swift runtime checks outside the hook writer. Their code is uncredited.
The first exploratory checkout failures are preserved in
oracle/initial-stock.json. The final test commands and outcomes are in
evidence.json.
