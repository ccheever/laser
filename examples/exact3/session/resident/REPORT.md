# Resident session audit

The five assigned files cover 3,698 Rust lines. Three test files now
have per-case evidence of replay through K. The 1,492-line source
remains partial. No production file is complete.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 1 | 446 | fixtures.rs has one failure and one ignored case |
| 1 | 1 | 1,492 | Partial state.rs |
| 2 | 3 | 1,760 | 38 original tests replayed through the linked actor |
| 3 | 0 | 0 | Stock failures and Rust actor work remain |
| 4 | 0 | 0 | Coordinator review only |

## What changed after the audit

The holder tape now protects the precedence of WrongSession over
owner, kind and generation checks. An independent copy with the
first two guards swapped failed four named tests. The persistent
ticket index now uses a compressed binary trie with at most 64
branches per traversal. It replaces the shifting sorted prefix in
five sets and two map indices. K also owns slot reuse, retention,
ask and cancel queues and mount sorting. The iterator compares the
borrowed ticket with the K key at every rank.

The joined graph now exercises history and selection directly. A
posted arrival survives record selection across a presentation reset.
Selection inclusion and checkpoint identity are checked on successive
resident prefix candidates. The Post boundary also checks exclusion
of another request before an engine reply. See AUDIT-RESPONSE.md for
the checks by finding and NOTES.md for the interfaces still needed.

## Checks on compiler 3214567e

- The Rust harvest matched all 141 committed vectors. All 180 tests
  passed on native O3, ASan and UBSan, Pilot and wasm32. A copy with
  the Rust source environment unset also passed all 180. Lean approved
  158 sites and retained 167 checks on each target.
- The 11-group build passed 183 tests on the same four modes and
  49 record round trips. Lean approved 4,227 sites with 2,857 residual
  checks on each target. The four vendored base files matched 007.
- The native differential ran one million iterations per listed
  entry, including the ticket trace and mount comparison, plus three
  million viewport checks. Each axis saw signed zeros, both infinities,
  a NaN and subnormals. The harness also checked a 1 MiB loan.
  research.md distinguishes the extracted Rust functions from the
  projected predicates.
- The 55 targeted mutations and the additional holder reorder were
  refused on wasm and in the Cargo-built controls. The refreshed
  auth and ticket sweeps refused 77 of 80 changes. The eight unchanged
  files retained 314 refusals in 319 changes. All eight equivalent
  mutations are explained in mutation-survivors.tsv.
- Seven paired loops of 10,000 digests of 4 KiB agreed. Median times
  were 41.797 ms in Rust and 41.818 ms in K, with no per-digest heap
  allocation. Descending insertion of 80,000 tickets and erasure of
  the lowest half took 6.063 ms in K and 1.733 ms in Rust. Each K
  arena row takes 40 bytes and the high-water capacity persists after
  erase. The measurements exclude the engine and Rust payload pools.
- The repository check passed 22 cap tests, issue formatting and LLP
  validation with 2,371 references and no unchecked references.

## Comparison with the pinned Rust source

Both unfiltered exact-session runs reported 427 passed, 16 failed
and 76 ignored with exit 101. Failure names matched. Both runs of
exact-session-host-engine passed 14 tests. The default check exited
zero. It compares failure names and detects a new failure even at
the same total. A separate test substituted one name and confirmed
that the command refused the regression.

| Assigned file | Passed | Failed | Ignored | Distinct K bindings per isolated case |
|---|---:|---:|---:|---:|
| src/state_tests.rs | 31 | 0 | 0 | 3–23 |
| src/state_tests/audit_regressions.rs | 5 | 0 | 0 | 6–16 |
| tests/fixtures.rs | 7 | 1 | 1 | No replay claimed |
| tests/notes_slice.rs | 2 | 0 | 0 | 16 |

All 47 assigned outcomes matched. Each of the 38 passing cases in
the three replayed files ran again alone. Each reached at least
one of the advance, checkpoint, holder or file checks in K. The gate
also refused a simulated trace containing only the initial digest.

The original suites reached 40 of 41 bindings. A supplementary
resize and style read exercised the viewport check. The Cargo unit
test executable refused 41 skipped calls, 41 altered answers and
a mismatched payload key. Two original tests also failed as expected
with both skip and result-change faults on drain and lookup. These
controls are separate from the unfiltered totals. See evidence.json for individual traces, commands
and the stock and linked failure output.

## Remaining limits

- state.rs still needs a reusable captured engine factory and an
  independently owned candidate. Rust retains the typed capabilities,
  Seen, Reply, Entry and Between values, Debug bytes, the full Op
  dispatcher, history and selection replay, engine and file effects.
  The factory reduction exits 2 on a stored function field.
- The state tests, audit regressions and notes walks exercise the
  linked decisions. They still depend on the Rust engine, typed edits,
  boards, test hooks and socket transport. Their replay does not prove
  full production ownership.
- fixtures.rs stops at a verify.incomplete diagnostic that differs
  from the stock expected text. The reduction fails on all three
  arms. The ignored web test needs the unavailable playwright-core
  carrier. Earlier explicit runs on both sides failed at launch.

BLOCKERS.md records the reductions, original failures and compiler
friction. The historical baseline.json predates the storage changes.
