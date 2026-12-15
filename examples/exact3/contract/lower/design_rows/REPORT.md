# Design rows audit

All 2,337 assigned Rust lines reached rung 3 at integration base
549c1a092f. The parent counts 2,340 newline segments, including the
empty segment at the end of each file. No row changed status.

| Highest rung | Files | Physical Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 complete | 2 | 1,126 |
| 3 partial | 1 | 1,211 |
| 4 | 0 | 0 |

## Seven checks

1. **Toolchain.** The environment, latest update and compiler agree on
   335a4d4504ee, which supersedes the earlier 378c10b8 reference in the
   request. Exact3 is fa6a2bcc0b30, built by rustc 1.100.1 (20ddd0171 2026-11-25).
   The clean run passed 111 reference tests with 679 vectors,
   705 three-arm tests and 701 Wasm exports. All six unchecked
   invariants flagged for lower are outside this group's join. No
   local f32 arithmetic was found.
2. **Portability.** A repository-root git archive of dbac033e3f ran
   with the lane variable and KPORT unset on Linux x86-64. Hashing
   paths, modes and contents of 56,512 files before and after the
   check and benchmark gave the same SHA-256, 1bde1cd7a51c0d990d7a3977befef0c619d3fe6c7d3ae54b79803f84c8ebeef2.
   Fresh results go to scratch. Benchmark linkage uses Cargo JSON.
   macOS arm64 was unavailable for execution.
3. **K without Rust.** With RUST_TREE and EXACT3_BASE unset and a fresh
   compiler cache, both modules compiled with no cache hits. Lean
   certified 1,971/3,063 sites. 1,092 runtime checks remain.
   All seven base files match snapshot 007.
4. **Runtime calls.** The stock and integrated runs matched all
   205 contract-lower and 25 exact-core-eval test names. The
   retained query matched the Rust publication. All 30 binding skips
   were detected. In this run 23 caused test failures, one changed
   the published result and six were caught only because the binding
   recorded no successful K call.
5. **Ledger.** The parent projection verified one row per path, with
   wc -l counts of 575 for control_roles.rs, 551 for theme/inherit.rs
   and 1,211 for theme/rows.rs. These are source files with embedded
   tests. All 9 in-file cases contributed Rust projections.
6. **Limits.** 1,000,000 generated iterations at seed 71 compared
   original Rust and K, including 594,612 invalid UTF-8 slices and
   all 256 byte tags. Four additional native tests passed for
   65,536 nested lets, 8,192 class branches, 100,000 token names
   and 2,048 reversed failures. K now checks counter overflow.
7. **Mutations.** All 42 deliberate faults failed on each of three
   arms. The seed 71 sample refused 86/88, with zero timeouts.
   Fresh sweeps rejected 8/8 for retention.lsrk and 7/8 for
   inherit.lsrk. The other nine files retained their results.
   oracle/sweep-pins.json records the compiler for each file.
   mutation-survivors.tsv explains the redundant diagnostic check
   and the shortcut for an empty dial table.

## Ownership and open checks

K owns class expansion, contrast warnings and message formatting in
control_roles.rs. It selects dials and partitions attributes in
theme/inherit.rs. In theme/rows.rs it groups occurrences, interns
payloads, schedules type and file queries, and orders failures.
K now selects the first retained font snapshot from packet flags.
The old cl_rows_left_reaches helper has direct replay evidence only.
The integrated Left query uses cl_rows_select. The partial file still
needs one shared generation spanning scan, binding and preview. Rust
retains syntax, Declared, scopes, shapes, the live LowerCx and Quiet
sink. The host executes Path::canonicalize, std::fs::metadata and
Metadata::modified. See NOTES.md and the bridge repro in BLOCKERS.md.

The optional joined parent run exited 1 before building. groups.py:86
reported `ValueError: groups/vendor/color/common.lsrk differs from shared warnings_content/vendor/color/common.lsrk`.
The parent coverage audit also exited 1 at inventory.py:41 with
`AssertionError: contract/lower/src/bundled.rs`. GROUPS.tsv lists assets
as done and its ledger still says partial. Both checks remain enabled.

The repository check passed its budgets, 22 regression tests, issue
format and reference validation. The seven paired batches of 200,000
plain places had medians of 2.411 ms Rust and 3.012 ms K. Combined
peak RSS was 117,796 KiB. This measures a small ABI call. See
oracle/bench.log for raw pairs and research.md for recovered failures.
