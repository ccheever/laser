# Resident session port

The five assigned files cover 3,698 Rust lines. No row was raised.
The source acquired more K-owned storage. Its tests still exercise
Rust behavior beyond the input tape. The plan classifies the audit
regressions as tests.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 4 | 2,206 | Rust tests without full input replay |
| 1 | 1 | 1,492 | Partial state.rs |
| 2 | 0 | 0 | Only projected behavior has differential evidence |
| 3 | 0 | 0 | The full integration gate failed |
| 4 | 0 | 0 | Coordinator review only |

## What moved

State now holds five K ticket sets and K indices for its held work
and saved replies. A persistent owner keeps a sorted prefix and
reuses freed payload slots. It also performs retention on rebuild
and owns the two pending ticket queues, including rollback of a
partially appended batch. Rust keeps the E::Capability, Seen and
Reply values in the slots K assigns. The test-only duplicate call
injection still uses a Rust map.

The scene bridge now passes UTF-8 components and spans. K sorts by
address and vector of strings, merges equal keys and computes the
ordered set differences. The Rust key ranking map is gone. Prefixes
use the published SesCheckpoint row directly. K checks the file
bytes read by std::fs during restore. See NOTES.md for the requested
engine, history and selection interfaces.

## Checks on compiler 3214567e

The installed compiler reported the same full pin as the prior
evidence. The full pre-edit check in baseline.json matched all 131
vectors, passed 161 K cases and rejected 40 targeted faults and 28
binding bypasses. Both pre-edit session runs had 427 passes, 16
failures and 76 ignored cases. Both dependent runs passed 14 tests.

- The post-edit check reharvested 131 identical vectors. All 168
  cases passed on native O3, ASan and UBSan, Pilot and wasm32 in
  the standalone and eight-group builds. The join also passed 49
  shared record round trips. Lean approved 136 sites with 151
  residual checks on each target. The join had 3,519 and 2,409.
- The seeded native differential ran one million iterations per
  listed entry, including a ticket trace and mount comparison, plus
  three million viewport checks across the three axes. Every axis
  saw both signed zeros, infinities, a NaN and subnormals. It also
  checked a 1 MiB input. The predicates used as partial oracles are
  distinguished from the pinned Rust definitions in research.md.
- All 55 targeted mutations and all 41 binding bypasses were rejected.
  The two new automatic sweeps refused 78 of 80 changes. The eight
  unchanged sweeps retain 316 refusals in 319 changes. See sweeps.tsv
  for pins and mutation-survivors.tsv for the five equivalent cases.
- Seven paired runs of 10,000 4 KiB journal continuations agreed.
  Median times were 41.434 ms in Rust and 41.454 ms in K. Neither
  digest loop allocates heap storage. This excludes actor memory,
  temporary adapter buffers and engine work.
- The repository passed 22 cap tests, issue formatting and reference
  validation.

## Unfiltered comparison

Both stock and linked exact-session reported 427 passed, 16 failed,
76 ignored and exit 101, with identical failure names. Both runs of
exact-session-host-engine passed all 14 tests. All 47 assigned
outcomes matched. Cargo exercised 40 of the 41 probed bindings,
including all 12 owner operations. The viewport validator ran in
the differential and bypass driver only. The whole check exited 1.

| Assigned Rust file | Passed | Failed | Ignored |
|---|---:|---:|---:|
| src/state_tests.rs | 31 | 0 | 0 |
| src/state_tests/audit_regressions.rs | 5 | 0 | 0 |
| tests/fixtures.rs | 7 | 1 | 1 |
| tests/notes_slice.rs | 2 | 0 | 0 |

The check used a single scratch Cargo workspace and ran the controls
in sequence. Both commands used the unmodified tests. Evidence includes
the exact failure names and output, filtered child totals separately,
the binding inventory and the calls observed during Cargo tests.
The failing integration gate remains enabled.

## What prevents completion

| File | Rust lines withheld | Missing capability or stock issue |
|---|---:|---|
| state.rs | 1,492 | Repeatable captured engine factory and live candidate lifetime |
| state_tests.rs | 1,436 | History projection of the posted arrival through ses_record |
| fixtures.rs | 446 | A matching verify.incomplete diagnostic in the pinned CLI and record |
| state_tests/audit_regressions.rs | 250 | Held selection lookup through ses_select_history |
| notes_slice.rs | 74 | CoreEngine completion carrying the typed Post verdict and effects |

The ignored web fixture also lacks playwright-core in this workspace.
Earlier explicit stock and linked executions failed at launch.
See BLOCKERS.md for the reductions and output. The lane changed
neither the pinned Rust source nor the compiler.
