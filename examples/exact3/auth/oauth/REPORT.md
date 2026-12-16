# OAuth after the second independent audit

The local branch is `lane/auth-oauth`. The integrated base for this run
is `aa4e82d684`. No change was made to the shipping Rust tree. See
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for R2-1 through R2-4 and F1 through F7 and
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

The audit confirmed the classifications. No row was promoted.
K now sizes metadata and receipt loans before copying them, and checks
decoded query names without allocating space for their values. The host
publishes matching offsets and bytes together after compaction.
The transport validates path and query windows separately from the
typed URL's authority. Oversized identity fields retain the pinned
Rust API's explicit u32 precondition. All seven variable byte
comparisons now use bounded slices.

Two production rows remain partial. A valid client ID or a live
record can exceed the controller bank in `session.rs`. A raw URL or the
decoded query names can exceed the u32 workspace in `config.rs`.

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

## Earlier compiler comparison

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

* **Verification** — Lean approved 2,302 sites and left 1,528 runtime
  checks. The audited program had 2,262 and 1,514. All 17 vendor files
  matched their recorded origins. The nine base files matched 007.
* **Standalone export** — A crate archive at `f7b8cb6ba0` passed build
  and replay with RUST_TREE and EXACT3_BASE unset. All 461 tests passed.
  The manifests matched for 124 files. Editing a scratch vendor copy
  then produced `AssertionError: vendor/base/text.lsrk`.
* **Generated comparisons** — All 7,000,000 release comparisons matched
  the original Rust. These cover token responses, refusals, schemes,
  endpoints, records, complete callbacks and scopes. The callback
  generator also checks the scheme with just the requested name space.
* **Replay** — 461 tests passed on native O3, ASan/UBSan, Pilot and
  Wasm under Node. These include 12 new Rust-derived audit cases for
  foreign records, empty ports and large Unicode host buffers. All
  38 explicit seeds failed an assertion. The driver records the first
  failing name after a passing run on the unchanged program.
* **Integration** — Unmodified Rust and the K overlay each passed
  85 OAuth tests and 34 Apple Auth tests with none ignored, including
  both Swift checks and seven Swift mutations. The separate
  `reviewer_same_turn_foreign_record` test passed in both builds.
  It failed against the n7 archive with `Ok(Superseded)` in place of
  `Err(StaleGeneration)`. The public probe matched. Eight OAuth test
  files and seven Apple Auth Rust files retained the original bytes.
* **Controls** — Per-entry checks distinguished all 31 public calls
  in the instrumented reference and overlay. Paired behavioral tests
  rejected all 38 generated binding skips and both Rust substitutions.
  The provenance checks use two compiled builds and the adapter source
  digests. They do not prove arbitrary alternative code is incorrect.

## Mutation sweeps

The 40-fault samples ran only for the six files whose implementation
or vectors changed. The first pass rejected 231 of 240 mutations,
including 213 in the module-specific stage. No run timed out. The
nine survivors corresponded to ten edits after expanding repeated
operators. Additional cases rejected five. The five equivalent edits
are explained in [mutation-survivors.tsv](mutation-survivors.tsv).
The earlier n3 path change is listed separately.

| Sample group | Modules | Initial refusals | Rechecked positions | Equivalent |
|---|---:|---:|---:|---:|
| Round 2 and subsequent name checks | 6 | 231 / 240 | 10 | 5 |
| Retained update 7 session buffers | 1 | 38 / 40 | 2 | 1 |
| Retained update 4 | 6 | 191 / 240 | 51 | 6 |

[The sweep manifest](oracle/sweeps/inputs.json) records the compiler
pins, input digests and historical sources. The update 4 pin was
`9d7587d8ff26367b49c573e7b913cfbdd79e2d64`. The earlier nonterminating
config mutation at line 109 belonged to that historical run. The two
native processes were stopped by PID. The current config sample ran
with a time limit and the new first-refusal driver.

## Measurements

[The update 7 benchmark](oracle/benchmark-update7.csv) alternated eight
pairs of 20,000 account keys. The medians were 186 ns per key in Rust
and 425 ns in K. The median paired K/Rust ratio was 2.00. Combined peak
RSS was 5,600 KiB. The host was shared. This sample measures the key
function alone and cannot establish a change in sign-in performance.

## Repository checks

Offline `npm run check` passed all budgets, 22 regression tests and
issue formatting. The reference check covered 337 LLP documents and
2,371 references in 66,342 files with zero errors or unchecked references.

## Earlier failures and resolutions

* The reference trace initially missed two getters. The public probe now
  reads the revision and turn explicitly. A repeated run then stopped at
  `AssertionError: Rust oracle changed` because Cargo reused a traced
  reference library. Updating the scratch source timestamps on each
  workspace copy fixed the issue without filtering the generated output.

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
