# Apple gesture session report

The single assigned file, apple/src/gestures.rs, remains **partial at
rung 2**. No row was raised. There are no Rust test files assigned to
this group. The compiler pin is 3214567e49a7c269f30b969994aa3e2fde1541a2
and the Rust pin is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 1 | 1,500 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

## What moved into K

The owner retains the motion event fields, velocity bits, committed
targets, haptic kinds and string-bearing commit payloads. K selects
the queued events and copies pending text into a separate byte arena
so it survives the next publication. K also resolves clock ties.
The original arm64 Rust session chose positive zero where the first
adapted run returned negative zero. The corrected implementation
matches the optimized zero-pair probe and the full timestamp trace.

Six lines directly depend on lending the original typed slice.
The lead requires the provider to keep that slice until the next
publication or drop. The owner ABI rejects even the numeric borrow
in repro/event_loan.lsrk at line 8. The provider keeps the original
Rust enum and strings, projects motion arguments, supplies temporary
buffers and calls the motion engine, runtime and foreign pointers
listed in coverage.csv. The binding limits a single slice to i32::MAX
and the byte pool uses u32 offsets. Giant inputs remain unverified.

## Checks

The pre-edit group run exited 1 in integration. The full group check then
exited 0 with matching stock diagnostics and failure names. The
original Cargo exits remain in evidence.json. The full_suite flag
remains false.

| Check | Result |
|---|---|
| Release owner under Lean | 296 approved and 136 residual sites |
| Native O3, native ASan/UBSan, Pilot and Wasm | 221 passed on each |
| Stock Rust versus native adapter | 191 of 191 rows matched |
| C entry controls | 23 skips and 23 Rust replacements refused |
| K result propagation | 12 changed answers observed plus both scroll and commit discard controls refused |
| Registration and UTF-8 split | One million each, zero mismatches |
| Special floating-point inputs | 319 rows matched, including all four signed-zero pairs |
| Seeded mutations | 176 refused, no timeouts |
| Bounded-owner Wasm tests | 3 passed |
| Focused session and image consumer | 5 and 1 passed |
| Separate Cargo image gesture consumer | 1 passed |

Each of bridge and store rejected 40 faults. Four unchanged files
retained their 24-fault samples at the same pin. The first store run
missed three faults. The revised tests rejected all three. See
research.md for the failures and the replay details. A disposable
group copy with the lead's three extra cases passed 224 Wasm tests
and the large-payload and limited-memory retry checks. The combined
nine-group runner was outside this group's write scope.

The Cargo suites still block rung 3. All 47 session unit tests passed,
including both snapshot cases. The session and inputs run passed 138,
failed two and ignored two. Both Swift source checks failed on stock.
Swift has 23,066 lines against a ceiling of 23,000 and ModuleCarrier.swift
contains a static variable. The image library tests hit six E0308 errors
in input_order_tests.rs and one E0502 in navigation_tests.rs in both
builds. Focused cases overlap the Cargo counts.

## Baseline and repository checks

For 1,000 detent transactions, median stock time was 406.50 ms with
2,801,664 bytes median peak RSS. The K facade including motion and
adapters took 937.89 ms with 2,998,272 bytes. All seven pairs returned
checksum 27,000. The host was shared and sample times varied. See
baseline.json for the raw measurements.

The Node 24 repository gate exceeded 60 seconds and reported five
failures in 61.31 seconds. All four components passed separately,
including seven budget categories, 22 regression tests, issue formatting
and 2,475 references in 337 LLP documents.
