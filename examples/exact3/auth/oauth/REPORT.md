# OAuth port handoff

Branch `lane/auth-oauth` replaces all six production modules in a scratch
copy and runs the original OAuth and Apple Auth tests against the K
archive. Shipping Rust is unchanged. This remains an experimental port.

## Coverage

The inventory contains 14 files and 7,814 physical lines. Highest
evidence rung counts are 0 at rung 1, 0 at rung 2, 14 at rung 3 for
the implemented scope, and 0 at rung 4. Of six source files, error and
lib are complete. Config, session, refresh and transport are partial.
Four test files are replayed. Four are partial due to 24 platform
exclusions. See coverage.csv for counts by file.

## Checks

The full ./check.sh run after the merge passed on macOS arm64 with
base 006, Laser 2f0700f0, Exact3 fa6a2bcc and Rust 1.100.1. See
evidence.json for complete pins, commands, test names and hashes.

* Lean approved 2,183 sites and left 1,417 runtime checks.
* All 366 tests passed on native -O3, ASan/UBSan, Pilot and Wasm under
  Node. They comprise 271 vectors, 82 traces and 13 private tests.
* The gate rejected 20 seeded K changes. Separately, 17 kmutate samples
  across 11 files were refused after adding cases for four survivors.
* The optimized grammar comparison matched a million inputs each for
  tokens, refusals, callback schemes, endpoints and stored records.
* The unmodified upstream and K-backed builds each passed the same 85
  OAuth and 34 Apple Auth tests with no ignored tests. This includes
  the two hourly Swift tests and their seven seeded host changes.
  The detached refresh probe matched too. Bypassing the dispatcher
  failed the expected test.
* A separate check compared the eight test files, Apple Auth Rust
  sources, source digest, pins, case names, input line counts and all
  coverage paths. All matched.
* npm run check passed budgets, 22 regression tests, issue format and
  1,675 references across 271 LLP documents with no errors or unchecked
  references.

## Boundaries

This host excludes 24 Unix file-store cases under the original cfg.
The memory journal cannot establish crash durability or file locking.
The remaining source boundaries are the public Rust strings and Url,
the backend's borrowed conditional callback, Flight and lease guards,
backing vectors, clock, entropy and platform HTTP/TLS. The K ABI has
no Rust callback type and forbids storing a Slice field in a record.
The shared Unicode workspaces are bounded. Matching sampled URLs is
insufficient to establish complete WHATWG equivalence. Constant-time
code generation and multi-gigabyte inputs remain unverified. Portable
vectors and kmutate are samples. Only the native integration covers
every enabled Rust test. BLOCKERS.md records examples and diagnostics.

After the base 006 update, the account_key medians were 158 ns in Rust
and 289 ns in K. The median paired ratio was 1.84. Combined peak RSS
was 5,600 KiB. Eight pairs of 20,000 calls ran on a shared machine. Raw
times are in oracle/baseline.csv, oracle/final-bench.csv and
oracle/benchmark-006.csv.

## Earlier failures and resolutions

* Full workspace resolution reported `can't checkout from https://github.com/expo/ibex3: you are in the offline mode`.
  The harness copies only the five reachable path packages. Offline
  resolution initially reported `failed to select a version for the requirement
  getrandom = "^0.4" (locked to 0.4.4)`. One missing-dependency fetch
  populated the cache. Subsequent Cargo commands ran offline and locked.
* A first overlay kept helper examples and failed with
  `error[E0601]: main function not found in crate errors` and
  `error[E0425]: cannot find function bytes in this scope`. The driver
  now separates examples and suites. Correcting a generated local name
  also resolved `error[E0425]: cannot find value result in this scope`.
* Swapped issuer and subject spans produced `left: Err(IssuerMismatch)`.
  Failed test summaries were 5 passed / 1 failed, 3 / 7, 0 / 12 and
  12 / 51. Correcting the frame layout fixed all 71 failures.
* Whole grants policy imports reported `oauth.function 272 failed Lean
  cutpoint check` and `oauth.function 274 failed Lean cutpoint check`.
  The build imports the used host declarations and omits the two unused
  policy routines. The selected module passes Lean.
* The first fault sweep reported `FAIL test_oa_trace_61` and
  `FAIL test_oa_trace_71`, with `80/82 passed`. The saved error from one
  deletion triggered another confirmation after the next deletion.
  Clearing the completed action fixed both traces. One clean rerun
  was stopped to include the consumed-request lifetime correction.
* The first kmutate pass accepted four changes. New cases for callback
  code, retry fences, empty tagged access and token type refused each
  on rerun. The runtime bypass and seeded failures in the final gate
  are expected negative controls.
