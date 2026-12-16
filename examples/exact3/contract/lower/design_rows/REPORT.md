# Retained design rows

**No rows promoted.** At bd934f48ec the requested theme/rows.rs remains
partial at rung 3. The other two assigned files remain complete.

| Highest rung | Rust files | Physical lines |
|---|---:|---:|
| 0, 1, 2 and 4 | 0 | 0 |
| 3 complete | 2 | 1,126 |
| 3 partial | 1 | 1,211 |
| Total | 3 | 2,337 |

## Shared interfaces

* K reads a File projected to the styles namespace. It indexes authored
  Attr and Expr uses, selects raw declarations and suppresses explicit
  overrides. The conditional class pairing callback remains external.
* K interns all Ty forms during grouping. The checked scope walk and
  local tables own nested let bindings. Root names, opaque scope pushes,
  member lookup and unification need live checked providers.
* K looks up bound measures and declared families, dispatches style
  checks and writes selected diagnostics and origins. Rust still
  supplies family parsing, value and token checks, text substitution
  and file observations.
* The K-only lifecycle test exercises checked regions and retained
  scan tickets. The Rust query does not lend a job or scan owner.
  It retains syntax, typing, fonts and the quiet binding across calls.
  Design and Folding, row diagnostic and font checks, and declared
  icon and font identities remain open in the parent's inventory.
  [NOTES.md](NOTES.md) specifies the missing inputs for the lead.

## Verification

The [evidence](evidence.json) records compiler 3214567e49a7, Exact3 fa6a2bcc0b30
and rustc 1.100.1 (20ddd0171 2026-11-25). Both K modules also built from an empty cache
without Rust. Lean certified 2,501/4,057 sites and left 1,556
runtime checks. Seven base files matched snapshot 007.

* 111 reference tests reproduced 679 vectors.
  719 tests passed on optimized native, ASan/UBSan and Pilot.
  Node passed 715 group Wasm tests.
* The overlay matched every passing test name in contract-lower
  (205) and exact-core-eval (25). The supplemental
  retained query matched the original Rust output byte for byte.
* The check caught all 39 skipped calls. Of these, 33 failed
  the test, 0 changed output and 6 needed the completion check.
  All 13 replacements of successful K answers with refusals failed
  their witnesses with the completed call still recorded.
* 1,000,000 generated comparisons at seed 71 covered 594,612
  invalid UTF-8 inputs and all 256 byte tags. Seven native stress
  tests passed, including 65,535 active local slots, a 65,536-message
  batch and a 100,000-name cycle.
* All 54 deliberate mutations failed on all three arms. The five
  edited files rejected 36 of 40 sampled changes with zero timeouts.
  Including the previously recorded files, 122/128 were refused.
  [Six equivalent changes](mutation-survivors.tsv) have written proofs.
* An archive of bd934f48ec ran on Linux x86-64 without KPORT or
  LANE_ROOT. Names, modes and contents of 63,263 files had identical
  SHA-256 before and after the check and benchmark, de898b64e3bd6a1ba1d1c0da4f969fcf323f173d12befb8806b6825ae296df40.
  macOS arm64 was unavailable.

## Shared checks and timing

The parent coverage audit passed for 186 paths. Its ledger counts
2,340 newline segments here. The physical counts are 575, 551 and
1,211 in ledger order. The repository passed 22 regression tests,
budgets, issue format and reference validation.

The [joined run](joined.json) passed after staging the current sibling
adapters and expressions/visits.lsrk in scratch. The combined library
used 558 files. Lean certified 31,890 of 50,290 sites. The parent
runner passed 205 lower tests, 177 exact-engine-origin tests, 25
exact-core-eval tests, 110 CLI tests and 12 termination tests. Separate
runs passed all three ignored width tests and both ignored sessions.
Another 25 probes passed. See the [suite totals](oracle/joined-suites.tsv)
and [staging details](BLOCKERS.md). No shared source was edited.

Seven paired batches of 200,000 plain places took a median 8.336 ms
in Rust and 8.920 ms in K. Combined peak RSS was 122,252 KiB.
This measures one ABI operation. See [raw pairs](oracle/bench.log)
and [research notes](research.md).
