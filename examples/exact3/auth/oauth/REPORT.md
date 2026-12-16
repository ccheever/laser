# OAuth on compiler update 7

The local branch is `lane/auth-oauth`. The integrated base for this run
is `03cc742837`. No change was made to the shipping Rust tree. See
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

No row was promoted. Two production files gained more K-owned work.

* **session.rs** — K now plans incoming byte loans, encodes scopes in
  bounded pieces and publishes the URL across windows. The previous
  Rust length framing is gone. A u64 cursor can cross 4 GiB, but the
  controller still needs a u32 bank for its other fields. A large valid
  client ID can make construction return Storage.
* **config.rs** — K sizes and checks one URL at a time. The previous
  Rust loop that substituted empty URLs and the diagnostic cache are
  gone. A single URL or its query workspace can exceed the slice ABI.

[BLOCKERS.md](BLOCKERS.md) describes the affected line ranges and the
[minimal reproducer](repro/slice_capacity.lsrk). The length tests use
synthetic sizes. The public probe actually crosses 64 KiB, including a
split inside a Unicode character. No 4 GiB allocation was attempted.

Four partial test rows have 24 disabled cases covering 775 lines of
test functions and attributes. The public OAuth file-store constructor
returned Unavailable on Apple. One test is Linux-only and 23 exclude
Apple and Android. The suite requires all of them on Linux. No Linux
runner was available here. Memory traces do not establish disk crash
recovery, interprocess locking, staging or umask behavior.

## Before edits

The checkout stopped at `AssertionError: vendor/base/codec.lsrk` because
the manifest named 006 and the integration now published 007. All nine
base files were byte-identical. Before editing, I ran the full check in
an unmodified crate-only archive of `03cc742837`. [That run](oracle/evidence-update7-before.json)
passed 438 tests on all four targets, 26 explicit seeds, six million
generated comparisons, 85 OAuth tests and 34 Apple Auth tests per build.
All 33 binding skips and both Rust substitutions were rejected. On the
same joined source Lean approvals rose from 2,225 to 2,230 and residual
checks fell from 1,498 to 1,493. The checkout now identifies 007 and
still requires matching bytes and the newest snapshot.

## Checks on macOS-27.0.1-arm64-arm-64bit

The compiler pin was `3214567e49a7c269f30b969994aa3e2fde1541a2`.
The Exact3 pin was `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`.
Rust reported `rustc 1.100.1 (20ddd0171 2026-11-25)`.

* **Verification** — Lean approved 2,262 sites and left 1,514 runtime
  checks on the expanded program. All 17 vendor files matched their
  recorded sources. The secrets predicate comes from the pinned
  `49a000de2` copy. All nine base files match 007.
* **Standalone export** — A crate archive at `444a1a4bf7` passed build
  and replay with RUST_TREE and EXACT3_BASE unset. All 446 tests passed
  and the before and after manifests matched for 114 files. Editing
  a scratch copy then produced `AssertionError: vendor/base/text.lsrk`.
* **Generated comparisons** — All seven release grammars matched a
  million inputs each. Token responses, refusals, callback schemes,
  endpoints, records and complete callbacks retain the previous
  generators. The new scope grammar compares the public constructor
  and the emitted form suffix. URL comparisons exercise the requested
  buffer sizes on the same inputs.
* **Full checkout** — 446 tests passed on native O3, ASan/UBSan,
  Pilot and Wasm under Node. They comprise 278 Rust vectors, 8 validation
  order cases, 17 audit cases, 82 traces, 23 boundaries, 24 private
  tests, 6 sweep regressions, 6 session buffer tests and 2 URL window
  tests. Each of 31 seeded K changes produced at least one test failure.
  The version 2 reports confirmed completion and all expected names.
* **Integration** — The original and the K overlay each passed 85 OAuth
  tests and 34 Apple Auth tests with none ignored. These included both
  Swift checks and seven Swift mutations. All eight OAuth test files
  and seven Apple Auth Rust files matched the original bytes. The
  public probe matched on both builds. Instrumentation saw 31 public
  entries. The paired controls rejected all 37 binding skips and both
  Rust substitutes.

## Mutation sweeps

The original 11 modules, tests and results are unchanged. Their pin
is `9d7587d8ff26367b49c573e7b913cfbdd79e2d64`. Of 440 samples, 366
were refused. One of those changes at config.lsrk line 109 stopped
advancing on invalid UTF-8. Its two native processes were stopped by
PID. That refusal was due to nontermination. Replaying every matching
column for the 74 survivors gave 77 distinct edits. Tests rejected 69
and eight were equivalent.

The two added files were swept with the update 7 pin above.

| K module | Sampled | Initially refused | Rejected on replay | Equivalent |
|---|---:|---:|---:|---:|
| session_buffers | 40 | 38 | 1 | 1 |
| config_windows | 40 | 37 | 2 | 1 |

The new tests distinguish an exact-fit URL, a banned callback with
a query and a valid custom path resembling a numeric host. The two
remaining edits leave the answer unchanged at equality. [Sweep logs](oracle/sweeps)
and [equivalence arguments](mutation-survivors.tsv) cover both pins.

K owns the OAuth decisions and requests effects. The host supplies
backing allocations, Rust API representations, leases, clocks, entropy,
sleep, socket operations and TLS. No serde derive remains in the
adapter. The generated input sets sample URL and JSON behavior. They
cannot prove arbitrary WHATWG equivalence or constant-time execution.

## Measurements

[The update 7 benchmark](oracle/benchmark-update7.csv) alternated eight
pairs of 20,000 account keys. The medians were 186 ns per key in Rust
and 425 ns in K. The median paired K/Rust ratio was 2.00. Combined peak
RSS was 5,600 KiB. The host was shared. This sample measures the key
function alone and cannot establish a change in sign-in performance.

## Repository checks

Offline `npm run check` passed all budgets, 22 regression tests and
issue formatting. The reference check covered 337 LLP documents and
2,305 references in 60,872 files with zero errors or unchecked references.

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
