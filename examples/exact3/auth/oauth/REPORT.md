# OAuth audit follow-up

The local branch is `lane/auth-oauth`. The integrated base for this run
is `49a000de2`. No change was made to the shipping Rust tree. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for F1 to F7 and
[evidence.json](evidence.json) for the recorded commands and outcomes.

## Coverage

All 14 files have rung 3 evidence for the exercised portions. Highest
rungs 1, 2 and 4 each have zero rows. Only the coordinator assigns rung 4.
The inventory covers 7,814 physical lines. Each path occurs once in the
port's coverage files.

| Status | Files | Lines |
|---|---:|---:|
| Complete production | 4 | 857 |
| Partial production | 2 | 1,291 |
| Replayed tests | 4 | 1,486 |
| Partial tests | 4 | 4,180 |

The 32-bit slice limit can prevent validation of very large URLs or
storage of valid configurations. K validates client IDs and scopes in
UTF-8 chunks. K sizes the buffers before the adapter allocates them.
The boundary tests use length values through u64::MAX. No 4 GiB
allocation was attempted. [BLOCKERS.md](BLOCKERS.md) describes both
partial production rows and the ABI reproducer.

Four partial test rows have 24 disabled cases covering 775 lines of
test functions and attributes. The public OAuth file-store constructor
returned Unavailable on Apple. One test is Linux-only and 23 exclude
Apple and Android. The suite requires all of them on Linux. No Linux
runner was available here. Memory traces do not establish disk crash
recovery, interprocess locking, staging or umask behavior.

## Checks on macOS-27.0.1-arm64-arm-64bit

* **Compiler** — The installed Laser pin was `9d7587d8`,
  the Exact3 pin was `fa6a2bcc` and Rust reported
  `rustc 1.100.1 (20ddd0171 2026-11-25)`. Lean approved 2,225 sites and left
  1,498 runtime checks. The integrated source tree can be
  newer than the installed compiler. The executable and joined K source
  are identified by their recorded SHA-256 values.
* **Checkout and export** — The full check ran in Git. A crate-only
  archive at `26a528067` passed build and replay with both RUST_TREE
  and EXACT3_BASE unset. The before and after manifests matched for
  104 files. Editing a scratch copy of vendor/base/text.lsrk then
  produced `AssertionError: vendor/base/text.lsrk`. The original 17
  files matched their recorded origins, including all nine base 006 files.
* **Replay** — All 438 tests passed on native O3, ASan/UBSan,
  Pilot and Wasm under Node. These include 278 original Rust vectors,
  8 validation-order cases, 17 new audit cases, 82 journal traces,
  24 private tests, 23 boundary tests and 6 sweep regressions.
  All 26 explicit K faults failed assertions. Each of the six
  audit faults failed at least one fast test.
* **Rust comparison** — The six release grammars matched
  6,000,000 inputs across token responses, refusals, callback
  schemes, endpoints, stored records and complete callbacks.
* **Integration** — The reference and overlay each passed
  85 OAuth tests and 34 Apple Auth tests, including the two
  Swift checks and seven Swift mutations. Neither suite ignored a case.
  The separate public probe matched. The instrumented workspace observed
  all 31 public entries. Each of 33 binding skips and both realistic
  Rust substitutes failed its paired test. The OAuth tests and the
  dependent's Rust files were byte-identical to the pinned sources.
* **Mutation sweeps** — Each of 11 implementations received 40 changes.
  Kmutate reported 366 refusals and 74 survivors. One refusal was a
  nonterminating mutation of the invalid UTF-8 branch at config.lsrk
  line 109. Its two native test processes were stopped by PID. This
  result is separate from assertion failures. Replaying all matching
  columns for the survivors produced 77 distinct edits, of which
  69 failed tests and 8 were equivalent. The explanations are in
  [mutation-survivors.tsv](mutation-survivors.tsv). The initial and
  follow-up TSV files are in [oracle/sweeps](oracle/sweeps).

K owns the OAuth decisions and requests effects. The host supplies
backing allocations, Rust API representations, leases, clocks, entropy,
sleep, socket operations and TLS. No serde derive remains in the
adapter. The generated input sets sample URL and JSON behavior. They
cannot prove arbitrary WHATWG equivalence or constant-time execution.

## Measurements

[The update 4 sample](oracle/benchmark-update4.csv) alternated eight
pairs of 20,000 account keys. Median elapsed time per key was 392 ns
for Rust and 773 ns for K. The median paired K/Rust ratio was 2.43.
Peak RSS was 5,584 KiB for the combined process. Shared host load and
the concurrent gate varied across pairs, particularly the second one.
These samples cannot establish a compiler regression or a performance
improvement across the OAuth API.

## Repository checks

The offline `npm run check` passed the repository budgets, 22 regression
tests and issue formatting. The reference check covered 299 LLP documents
and 1,889 references in 39,644 files with zero errors or unchecked references.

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
