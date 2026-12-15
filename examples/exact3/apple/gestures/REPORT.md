# Apple gesture session report

One assigned file, apple/src/gestures.rs, is partial at rung 2 on
335a4d45. No Rust test files belong to this group. No file is complete.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 1 | 1,500 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

K now retains both queues and tagged commit data in five arenas. It
compacts retained bytes on detach, matches motion replies, compares
all style target fields and stages borrowed snapshot text. The typed
last event batch still lives in the Rust adapter. A borrowed slice
cannot escape a K owner method, even for u64 events. See
repro/event_loan.lsrk and the lane BLOCKERS.md. The loan directly
affects six lines (0.4%). The adapter also projects dependency types,
lends scratch space, invokes motion calls and walks callbacks. Its
generated owner binding rejects single slices longer than i32::MAX.
The K byte pool uses u32 offsets. Giant inputs remain unverified.

| Check | Result |
|---|---|
| Lean release owner | 210 approved, 107 residual |
| Native O3, ASan/UBSan, Pilot and Wasm | 200 passed on each |
| Adapted reference trace | 184 of 184 rows matched |
| C entry bypasses | 23 of 23 refused |
| Registration and UTF-8 split | One million inputs each, zero mismatches |
| Seeded mutations | 12 per file, 72 of 72 refused |
| Focused native tests and image consumer | 5 and 1 passed |

The full check exited 1. All 47 session unit tests passed, including
the two snapshot cases. The full session suite passed 80 and failed
two Swift source checks. Inputs passed 58 and ignored two. Cargo
passed the image gesture consumer by itself. The image library tests
failed to compile on six None arguments where bool was required and
one borrow conflict. These test files were unchanged. Both Swift
failures reproduced on the original tree. Swift has 23,066 lines
against a ceiling of 23,000 and ModuleCarrier.swift contains static
state. The failures block rung 3 independently of the event loan.

For 1,000 detent transactions the median stock result was 281.31 ms
and 2,785,280 bytes peak RSS. K with adapters took 646.28 ms and
3,014,656 bytes. See baseline.json for all seven measured pairs.
The shared host was busy.

The Node 24 repository gate timed out after 61.61 seconds. All four
checks passed separately, including 22 budget tests and 2,169
references. See research.md for failure history and evidence.json
for commands, diagnostics, pins and counts. The next work requires a
native borrowed view of owner storage and fixes to the pinned suites
outside this group.
