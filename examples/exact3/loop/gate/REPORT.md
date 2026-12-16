# Gate group report

Partial port on lane/loop-g-gate. The owned scope is seven pinned files
and 4831 Rust lines. No full gate replacement or rung 3 claim.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 6 | 3341 | Five test files partially exercised and one Rust-only census |
| 1 | 0 | 0 | |
| 2 | 1 | 1490 | gate.rs partial |
| 3 and 4 | 0 | 0 | |

K derives Cargo commands, classifies preparation, replaces absolute paths,
charges phases, decides budget and verdict policy, orders pending commands
and their confirmations, drives build-directory pruning and acquires the
private index. Rust still owns outer execution and discovery, Git snapshot
reads and comparisons, receipt and history services, file operations,
report tables and serde, and parts of failure formatting and persistence.
The README maps the intended interface and implemented subset.

## Evidence

In laser/examples/exact3/loop/gate, bash check.sh compares the original
and adapted dispositions. See evidence.json, oracle/stock-failures.log,
oracle/stress-result.txt, mutation-survivors.tsv and research.md.

* Native and wasm32 release builds each have 343 Lean approvals and
  174 residual checks. The 366 primary cases pass on optimized native,
  forced-check sanitizer, Pilot and Wasm. The supplemental protocol
  suite passes 18 on the three laser test arms, 15 shared with primary.
* Three native comparisons ran 1000000 iterations each. All 23 named
  source mutants and 23 contract bypasses were rejected. Of 240 sampled
  source mutations, 224 were rejected directly and 12 on supplemental
  probes. Four equivalent changes are explained in the ledger.
* Default control and adapter each had 81 passed, three failed and
  four ignored across 88 tests. Both opt-in processor tests passed
  (one case per run). The additional directory stress test failed
  in both runs before filling the directory.
* bash check.sh bench produced nine paired samples on 420000 predicate
  calls. Latest median Rust 190833 ns and K 459000 ns, joint peak RSS
  3031040 bytes. No whole-gate performance claim.

## Blockers and remaining work

* No receipts or dispatch group landed. Integration still needs typed
  key, history, timing control, execution and test evidence calls. The
  parent must remove duplicate placeholders. Its combined driver failed
  before tests with AssertionError: ('inventory', 'rows in both ledgers').
* Cargo metadata found no real dependent at this pin. No binary fixture
  can supply the missing dependent for rung 3.
* The two day_two failures and missing Bun fixture also fail in stock.
  One day_two failure reports revision:home-path and the other prints
  only a failed gate assertion. The extra stress failure is NotFound
  reading target/debug/deps. One case is Linux only. The whole-workspace
  seed requires a real Git HEAD absent from the supplied Rust tree.
* See BLOCKERS.md for exact excerpts, harness repairs and remaining
  ownership and size limitations. No compiler patch or host workaround
  for a new compiler defect was needed.

The repository npm run check passed all 22 caps regression cases, issue
formatting and the LLP reference and metadata checks.
