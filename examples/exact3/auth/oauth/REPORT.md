# OAuth port audit

The local branch is `lane/auth-oauth`. The port replaces all six OAuth
production modules in a scratch workspace. Shipping Rust and the
pinned oracle remain unchanged. The evidence applies to macOS-27.0.1-arm64-arm-64bit.
A Linux run remains outstanding.

## Seven audit steps

1. **Compiler and tools** — The merge was current. The environment selected
   Laser `2f0700f0`, Exact3 `fa6a2bcc` and
   `rustc 1.100.1 (20ddd0171 2026-11-25)`. Lean approved 2,222 sites and retained
   1,490 checks. The compiler source diff against the pin was empty.
   No OAuth entry appeared in SILENT-FINDINGS. The seven dynamic byte
   comparisons have bounds checks and mismatch cases. There are no f32
   arithmetic expressions, i64 slices or arenas in the implementation.
2. **Clean archive** — Exported `git archive HEAD` at `56fe663cb` and
   extracted it with tar in scratch. The full `./check.sh` passed without
   Git metadata. The before and after SHA-256 manifests of all 97 files
   in the archived crate matched. The check writes evidence under
   CARGO_TARGET_DIR. The checked-in copy is from that run.
3. **Independent build** — `env -u RUST_TREE -u EXACT3_BASE ./check.sh build`
   passed in the archive. All 17 dependency snapshots matched upstream
   byte for byte.
4. **Runtime calls** — The reference and overlay each passed
   85 OAuth tests and 34 Apple Auth tests with no ignored cases.
   Both Swift checks ran, including seven Swift mutants. A separate
   public probe matched. The scratch audit observed all 31 public
   functions and methods. Skipping each of 28 distinct K bindings in turn
   failed its paired test. The unmodified tests and the dependent's Rust
   sources matched the pin after the overlay.
5. **Coverage** — All 14 rows have rung 3 evidence for the exercised
   scope. Rungs 1, 2 and 4 have zero rows as highest rung. The six complete
   source files have 2,148 lines. Four replayed test files have 1,486 lines.
   Four partial test files have 4,180 lines. The inventory totals 7,814
   physical lines. Each path occurs once across the port.
6. **Refusals and limits** — 409 tests passed on optimized native,
   ASan/UBSan, Pilot and Wasm under Node. These include 278 Rust vectors,
   8 validation-order cases, 82 effect traces, 24 private tests and
   17 focused boundary tests. All 20 explicit faults were rejected.
   Six release comparisons matched 6,000,000 generated inputs across token
   replies, refusal objects, schemes, endpoints, records and callbacks.
   Oversized cursors and scratch requests are checked before use.
7. **Mutation sweeps** — The 11 implementation files received 40 faults
   each. Of 440 sampled changes, 327 failed immediately. The 113 surviving
   rows were replayed at every matching source position. Of 138 distinct
   edits, 129 failed expanded tests. The nine remaining equivalent edits
   are explained in [mutation-survivors.tsv](mutation-survivors.tsv).
   [Sweep reports](oracle/sweeps) include both original and replay results.

## Host boundary and limits

The four partial test rows contain 24 disabled cases covering 775 lines
of test functions and attributes. The public OAuth file-store constructor
returns Unavailable on Apple. One of these cases separately requires
Linux umask behavior. The [blocker report](BLOCKERS.md) gives each file's
share, the minimal K request and a Rust host probe. The gate requires
these cases on Linux. Memory traces provide no proof of on-disk crash
recovery or interprocess locking.

K owns OAuth policy, byte spans, state transitions, cleanup and publication.
The adapter supplies backing allocations, native API representations,
leased resources, entropy, clocks, sleep, sockets and TLS. It contains
no serde derives. The sampled URL grammar does not establish arbitrary
WHATWG equivalence. The u32 ABI, allocation failure on very large inputs
and constant-time behavior of compiler output remain limitations.
The portable vectors are a subset of native test behavior.

## Measurements

The [audit benchmark](oracle/benchmark-audit.csv) alternated eight pairs
of 20,000 account-key computations. Median times per call were 345 ns
for Rust and 420 ns for K. The median paired ratio was 1.11. Peak RSS was
5,600 KiB for the combined process. The earlier base 006 pair measured
158 ns and 289 ns respectively. Load on the shared host varied during
both samples. Neither measurement establishes end-to-end performance.

## Repository checks

The final `npm run check` passed repository budgets, 22 regression
tests and issue formatting. The reference check covered 271 LLP
documents and 1,709 references in 32,231 files with zero errors or
unchecked references.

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

* A scratch-only call counter initially missed nonblocking headers and
  receipt overrides. The added probe covers both and checks expiry and
  busy-lease refusals. A separate diagnostic wrapper once captured
  stdout alone and reported all 31 markers missing. The markers go to
  stderr. Capturing both streams matched the full gate and resolved it.
