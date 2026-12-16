# Resident session port

The resident actor is partial. The five assigned files total 3,698
Rust lines. No source file is complete and no Rust test file has a
full input replay. The table follows the session plan, which counts
the audit regressions as tests.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 4 | 2,206 | Test files without full replay |
| 1 | 1 | 1,492 | Partial state.rs |
| 2 | 0 | 0 | Only projected behavior has differential evidence |
| 3 | 0 | 0 | The full integration gate is red |
| 4 | 0 | 0 | Coordinator review only |

## Checks

- The stock harness matched all 131 committed vectors. The 161 tests
  passed on native O3, ASan and UBSan, Pilot and wasm32, both alone
  and in the eight-group session assembly. All 49 shared record
  round trips passed. Standalone Lean approved 85 sites and retained
  99 checks per target. The join had 3,466 and 2,357 respectively.
- All 40 targeted wasm mutations and all 28 binding bypasses were
  rejected. The eight automatic sweeps refused 316 of 319 changes.
  Three equivalent survivors have explanations in mutation-survivors.tsv.
- Seven pairs of 10,000 4 KiB journal continuations matched bit for
  bit. The median was 157.90 ms in Rust and 129.77 ms in K. Neither
  digest loop allocates on the heap. This baseline excludes engine
  storage and adapter allocations.
- The repository check passed all 22 cap tests, issue format and
  reference checks.

## Integration

The unmodified stock suite reported 427 passed, 16 failed and 76
ignored. All 14 tests of exact-session-host-engine passed. The
isolated web fixture failed before the edit because playwright-core
was unavailable. See BLOCKERS.md for its output and the discarded
overlapping build. The final comparison uses one Cargo workspace
and runs both controls sequentially.
