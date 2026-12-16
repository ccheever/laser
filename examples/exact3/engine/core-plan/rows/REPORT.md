# Core-plan rows

## Coverage

The assigned paths total 2,697 lines. Rung 2 applies to the tested
portions of all seven files. There are no files at rungs 0, 1, 3 or 4.

| Status | Files | Lines | Scope |
|---|---:|---:|---|
| Complete | 2 | 95 | rows/index.rs and rows/readers.rs |
| Partial | 5 | 2,602 | append.rs, rows.rs, rows/install.rs, rows/remade.rs and rows/runs.rs |

No test paths were assigned. The 2,602 lines describe affected files,
without implying K owns all the code on those lines.

## Results

- The replay compared 47 weighted selections, 94 map operations and
  159 trace records. The generated differential compared one million
  inputs per operation for length annotations, index reads, own-key
  recognition, address encoding and frame owner parsing.
- All 39 tests passed on optimized native, forced checks with sanitizers,
  Pilot and wasm32. Lean approved 846 of 1,355 suite sites. Runtime
  checks remain at 509. The native library approved 355 of 737.
- Twelve fixed faults were detected. All 43 generated binding bypasses
  and all 15 direct map wrapper bypasses were detected independently.
  The supplemental kmutate sweep refused 200 of 201 faults. Its one
  equivalent change modifies an unreachable fallback in index.lsrk.
- The seven alternating pairs of 188,000 selections had equal checksums.
  The measured Rust median was 38.31 ms, K 42.62 ms. Both median peak
  RSS measurements were 10,752 KiB. Timing is noisy.
- The parent ledger and joined verification passed for twelve groups.
  All 28 parent build steps passed, including the complete static link.
  The joined source had 9,492 of 16,544 Lean approvals. The repository
  gate passed with 22 of 22 budget tests, issue validation and reference
  checks.

## Integration

Stock and adapted Cargo each returned 101. Every one of the 637 named
test outcomes matched. The core-plan suite passed 457 and failed only
app_and_declared_fixture_plans in tests/census.rs. The exact-engine-origin
dependent passed 177 including its doc test and ignored two. The default
check exits 1 and preserves the original message.

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger

The stock and adapted census outputs are byte-identical with SHA-256
7158f7fd9ec1f0291dd2eee8151f9d7bc5ff4577443726eaf55cad303ecdc904.
The separate replay command passed after adding every-tag coverage,
generated address comparisons and the direct map wrapper audit.

## What remains blocked

- The pinned census rejects its own output. The reference and assertion
  must stay unchanged. Rung 3 requires a passing upstream ledger.
- Rows and remakes still need a mounted session with keyed slot and
  instance loans, nested evaluator callbacks and a reversible read set.
  Installation needs that session's commit and discard authority.
- The retained run patch requires that same owner for borrowed identity
  strings, triples and patch transfers. K already selects the edits.
- Append still calls the typed page landing, cache, forest, evaluator
  and key ledger providers. Final ownership needs the shared handles
  for those calls and their results.

See NOTES.md for the requested operations and BLOCKERS.md for the
compiler workarounds. The standalone owner builds without Rust. The
adapter keeps the remaining product logic explicit in the disposable
tree. No shared types or other groups were edited.
