# Retained design rows

**No coverage promotion.** The one requested file, theme/rows.rs,
uses all four shared K services. The existing producer cannot yet
retain a typed generation from scan to the last preview. That file
remains partial at rung 3. The other two rows remain complete.

| Highest rung | Rust files | Physical lines |
|---|---:|---:|
| 0, 1, 2 and 4 | 0 | 0 |
| 3 complete | 2 | 1,126 |
| 3 partial | 1 | 1,211 |
| Total | 3 | 2,337 |

## What moved into K

| Shared service | Behavior in theme/rows.rs |
|---|---|
| Expression occurrences | K allocates a visit for every representative and child occurrence. Ordered places read the corresponding offer through its visit. |
| Merged design and tokens | K admits the folded names for a query, builds reverse edges for both names and bases, and selects all reached rows. |
| Class sources | K resolves the current class through the style index, preserves ordered part 1 handles, and locates the original source for a style refusal. |
| Theme values | K retains tuple IDs during binding and selects default text and inherited flags for the quiet sink. |

[NOTES.md](NOTES.md) specifies what the lead must supply. The host
still retains the scan, syntax, font declarations, live scopes,
shapes and bound LowerCx. Rust runs class pairing, profile and fold
providers, the Quiet sink, type and style callbacks and host file
observations. The design cache and class handles currently expire
when each K invocation returns.

## Verification

1. **Toolchain.** Compiler 3214567e49a7, Exact3 fa6a2bcc0b30, rustc 1.100.1 (20ddd0171 2026-11-25).
   111 Rust reference tests reproduced 679 vectors.
   711 tests passed on optimized native, ASan/UBSan and Pilot.
   Node passed 707 group Wasm tests.
2. **Archive.** On Linux x86-64, a repository archive of 59b37d0211
   ran without KPORT or the lane variable. Paths, modes and contents
   of 60,628 files had identical SHA-256 before and after the
   check and benchmark, a71fe53fe4b0fe08ba3fef4b462935bd3135e0559f385e5b7380b09354af0344.
   macOS arm64 was unavailable.
3. **K without Rust.** Both modules built with zero cache hits and
   no Rust tree configured. Lean certified 2,113/3,325 sites,
   with 1,212 residual checks. Seven base files match snapshot 007.
4. **Runtime evidence.** The K overlay matched all 205 lower
   and 25 exact-core-eval passing test names from unmodified Rust.
   One extra retained query matched the Rust output. All 32 skipped
   calls were detected. In this run 26 caused test failures
   and six needed the completion check alone.
   All 6 replacements of successful K counts with refusals failed
   their Rust witnesses even with a recorded K call.
5. **Ledger.** The parent audit passed for 186 paths. Each assigned
   file occurs once. The parent counts 2,340 newline segments here.
   Physical line counts are 575, 551 and 1,211, in ledger order.
6. **Inputs and limits.** 1,000,000 generated comparisons at seed
   71 passed, covering 594,612 invalid UTF-8 inputs and all 256 byte
   tags. Five native stress tests passed, including 65,536 visits,
   duplicate declarations and tuple entries, and a 100,000-name cycle.
7. **Mutations.** All 46 deliberate faults failed on each of three
   arms. The four edited K files rejected 32/32 sampled faults.
   Storage ran on 335a4d4504ee, and query, tokens and providers
   ran on 3214567e49a7. With eight unchanged files the total
   is 94/96 with no timeouts. [Two equivalent changes](mutation-survivors.tsv)
   remove redundant early returns.

## Shared checks and timing

The parent coverage audit now passes at e8e8008207. The joined
command exited 1 before compilation at groups.py:63 with
`ValueError: unreviewed vendor difference: controls/vendor/color/common.lsrk versus vendor/color/common.lsrk`.
No joined test count is claimed. The standalone check remains
independent of this shared vendor gate.

The repository check passed all 22 regression tests, budgets,
issue format and reference validation. In seven paired batches
of 200,000 plain places, the median was 2.259 ms Rust and
2.665 ms K. Combined peak RSS was 116,784 KiB. This small ABI
measurement does not estimate full lowering time. See
[raw pairs](oracle/bench.log) and [research notes](research.md).
