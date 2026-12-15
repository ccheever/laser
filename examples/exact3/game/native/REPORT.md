# Native host port

Partial. No whole source or example file is complete. The adapter
replaces specific bodies and keeps the rest of Exact3 in Rust. The
source of record is examples/exact3/game/native on lane/game-native.
Coverage includes all 69 Rust files and 21,873 lines. The 21 local
implementation modules total 1,604 lines. Scaffolding counts are in
README.md. The shared files are unchanged, including base snapshot 006.

| Rung | Files | Scope |
| --- | ---: | --- |
| 0 | 29 | Platform aliases and uncredited tests or fixtures |
| 1 | 17 | Partial implementations with build credit only |
| 2 | 0 | Highest claim is differential only |
| 3 | 23 | 13 partial source or example rows and 10 replayed test files |
| 4 | 0 | No independent review |

## Evidence

The audit began on Laser 9d7587d8ff26367b49c573e7b913cfbdd79e2d64
with Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f,
rustc 1.100.1 (20ddd0171 2026-11-25) and Xcode 27.1 on macOS arm64.
The compiler advanced during the consumer build. Check evidence.json
for commands and entries, oracle/scope.tsv for the specific bodies and
oracle/cases.tsv for runtime observations.

- Lean verified native and wasm32 builds of 221 functions, with
  1,079 approved sites and 628 residual runtime checks. No wasm host ran.
- 2,358 of 2,358 passed in optimized native, ASan/UBSan and Pilot.
  There were 2,335 records and 23 private checks. The pinned library
  pass matched 417 records, including 77 private envelope cases.
  Native stress matched five million cases and ten additional PNGs.
- All 35 seeded changes were refused. The kmutate logs cover 126
  sampled changes across the 21 files. The four initial misses and
  one timeout prompted tests. See research.md and mutation-survivors.tsv.
- Cargo ran unmodified tests serially on the K overlay. Native passed
  241, ignored 22. Guide passed 22, ignored 0. Its end-to-end
  game called gn_capture. Native entered 62 distinct bindings,
  including all 60 required by the integrated rows. All 99 cases in
  the 10 replayed files entered K. This gives no ownership credit
  to unchanged callers.
- The aggregate repository gate timed out. The prescribed sequential
  checks passed seven budget categories, 22 of 22 caps tests, issue
  format, and 299 LLP docs with 1,841 references in 36,144 files,
  zero errors and zero unchecked at that checkpoint.
- All eleven optimized benchmark pairs agreed. Median time per
  100 images was 156.6 ms Rust and 1,176.0 ms K. Histogram storage
  was 2,048 bytes Rust and 1,024 bytes K. This is a local buffer
  comparison on a loaded host, not a process memory measurement.

## Outstanding work

1. Typed Game factories, callbacks with captures, thread-bound window
   and GPU trait objects and their teardown remain in Rust. K requests
   selected operations. See BLOCKERS.md for probes and file groups.
2. Rust still owns buffers and collections, frame encoding, assembly
   of reports and errors, some launch and live driver decisions,
   reload transactions and the session. Additional request protocols
   and portable storage are needed. No upstream API is faked in K.
3. Linux Vulkan, interactive surfaces, ignored and release-only cases
   and some Rust-only tests lack runtime evidence. screens.rs remains
   platform code. The differential corpus is incomplete.
4. Native-sound passed 33, ignored one and failed four quiet watchdogs
   (Cargo exit 101). Stock Rust reproduced the unseeded failure.
   A duplicate build was stopped after comparing sources. The package
   observations are from completed serial runs with the same library.
   There is no successful single-command run.
5. The initial update 5 verification failure was resolved when the
   shared Lean checker changed. This same source builds on 91ed8193
   with 1,081 approvals and 626 residuals. The three-arm replay
   passed 2,358 of 2,358. A separate rerun of remaining checks is in
   progress. No new integration result is inferred from the older run.
