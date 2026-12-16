# Apple gesture session report

The one assigned source file, apple/src/gestures.rs, is **partial at
rung 2**. There are no unassigned lines in the ledger and no Rust
test files in this group. No file is complete. This run used compiler
3214567e49a7c269f30b969994aa3e2fde1541a2 and Rust
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 1 | 1,500 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## Audit and ownership

AUDIT-RESPONSE.md maps G1 through G5 to their tests. Each of the
four external K mutations now fails its own test. F2 and F3 check
that a changed K answer reaches the caller even after other K calls
have succeeded. All six final mutation samples passed. The initial
failures and additional allocation tests are documented there.

K owns both pending queues, commit bytes, event loan IDs, validated
visitor rows and their text. It uses the shared hooks and reorder
collector. Rust retains the typed motion batch so it can lend
`&[GestureProgramEvent]`. A borrowed slice cannot escape a K owner
method on this pin. See repro/event_loan.lsrk. The adapter also
projects typed values, lends scratch space, invokes motion and calls
foreign pointers. Its binding limits each slice to i32::MAX and the
K byte pool uses u32 offsets. Giant inputs remain unverified.

## Results

| Check | Result |
|---|---|
| Release owner under Lean | 254 approved and 123 residual sites |
| Native O3, native ASan/UBSan, Pilot and Wasm | 217 passed on each |
| Stock Rust versus native adapter | 191 of 191 rows matched |
| C entry skips and discarded K answers | 23 skips and both discard controls rejected |
| Registration and UTF-8 split | One million inputs each, zero mismatches |
| Seeded mutations | 144 of 144 rejected, 24 per file, no timeouts |
| Additional bounded-owner Wasm tests | 2 passed |
| Focused native session and image consumer | 5 and 1 passed |
| Cargo image gesture consumer by itself | 1 passed |

The default check exited 1 at the integration stage. All 47 session
unit tests passed, including both snapshot cases. The full session
suite passed 80 and failed two Swift checks. Inputs passed 58 and
ignored two. Both Swift failures reproduced on unmodified Rust.
Swift has 23,066 lines against a ceiling of 23,000 and
ModuleCarrier.swift contains a static variable. The unchanged
exact_native image library tests stopped on six E0308 errors in
input_order_tests.rs and one E0502 in navigation_tests.rs.
These failures block rung 3. The focused and full counts overlap.
See evidence.json for commands, diagnostics and individual results.

## Baseline and repository checks

For 1,000 detent transactions the median stock result was 555.38 ms
with 2,818,048 bytes median peak RSS. The K facade including motion
and adapters took 1,335.45 ms and 3,080,192 bytes. All seven pairs
returned checksum 27,000. Host load varied across samples. See
baseline.json for raw measurements.

The Node 24 repository gate exceeded its 60-second budget in
61.66 seconds and again in 61.14 seconds on retry. All four
components passed separately, including
seven budget categories, 22 regression tests, issue formatting and
2,371 references in 337 LLP documents.

Further work requires a typed event view with the provider's lifetime
and fixes to the pinned suites outside this group's ownership.
