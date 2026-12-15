# Forma edit follow-up

**The group remains partial.** All ten assigned paths occur exactly once
in coverage.csv across the port. Rungs count the size of each original
Rust file. They do not measure translated statements.

| Highest rung | Files | Original lines |
|---|---:|---:|
| 0, assigned tests | 5 | 2,658 |
| 1 | 0 | 0 |
| 2, source modules | 5 | 2,419 |
| 3 or 4 | 0 | 0 |
| Total | 10 | 5,077 |

The lane advanced from 9d7587d8 to 91ed8193 before the full run began.
The recorded toolchain is rustc 1.100.1. The reference stayed at
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The integration merge brought
in the K Forma history implementation. The group and combined adapters
run in scratch. No original compiler, Exact3 source or test was edited.

## What changed

K now selects written rows, checks expression shapes, finds current
history rows and detects paint-order conflicts. It preserves parameter
spellings in an indexed table, validates the complete component
projection, and requests file metadata when retaining the last whole
snapshot. Dynamic string comparisons use checked byte windows. The
combined build adds the landed K design parser and history provider.
The Contract component language still needs its own parser.

## Verification

* The stock capture and group adapter passed all 82 assigned tests.
  Nine boundary probes passed. The 339 operation calls including probes
  gave 64 distinct request and answer pairs.
* The standalone replay passed 348 group cases and 64 provider cases on
  optimized native, ASan/UBSan, Pilot and freestanding Wasm in Node. Lean
  approved 1,135 of 1,756 production sites in the group and 673 of 1,435
  in the design dependency. Residual checks remain enabled.
* Four deterministic million-iteration comparisons matched Rust for line
  and span operations, design-operation lists, request fields and splits,
  and Forma designs. Design history also matched on 11,694 comparisons
  and 11,694 reversions. The design parser returned 733,754 refusals and
  the operation parser 680,502.
* All 20 directed faults failed their replay. Four of 68 sampled mutations
  initially survived. New malformed-path, completion, spelling and record
  cases rejected all four on rerun. The final sampled result is 68/68,
  four per file with seed 1. This is a sample. No file claims complete.
* The original check recorded 346 group cases and the four initial
  survivors. The mutation_followup field and oracle/mutations.tsv give
  the retry. See oracle/standalone.json for the final 348 plus 64 cases.
  The two additional group cases exercise the new guards.
* The literal benchmark ran nine pairs of 80,000 calls. Median Rust and K
  elapsed times were 11.817 and 6.709 ms. Maximum backing was 32 and 80
  bytes respectively. The paired process reached 2,441,216 bytes RSS.
  See oracle/baseline.txt. The result is specific to this small workload.
* npm run check passed, including all 22 budget tests and reference checks.

## Runtime coverage

The combined adapter returned the same 32 probe answers as Rust. All
35 single-binding bypasses failed a test or changed an answer. In the
separate integration trace, 78 of 82 cases reached at least one K binding.

| Assigned tests | Passed | Observed K calls in this many cases |
|---|---:|---:|
| forma_rows_bound | 19/19 | 18 |
| forma_rows_check | 39/39 | 37 |
| forma_rows_shorthand | 5/5 | 5 |
| forma_rows_style | 7/7 | 7 |
| forma_set_param | 12/12 | 11 |

The four cases with no receipt exercised reused lowering, a worst-case
write budget, a reused row map and a direct app parameter build. Even
the two files with receipts in every case call the compiler directly.
In particular, the assigned cases reached operation processing and
metadata queries but did not reach the row-edit bindings. Their checks
come from the differential probes. No test file claims full replay.
See oracle/trace.json for each case and symbol.

## Remaining blockers

1. The package gate is red. Stock, group and combined runs each
   recorded 1,813 passed, 82 failed and one ignored. Test names and
   statuses matched including multiplicities. All three exited 101.
   The integration executable aborted with a stack overflow. Failing
   targets were compile_cost, it, llp1248_wave1, pages, ported and vnext.
   The notes app exceeded 33,762,858 instructions. Stock used 34,171,387,
   the group run 34,208,830 and the combined run 33,937,206. The broader
   Forma runs each passed 409 and failed the SVG-only grouped icon case
   and the absent design token diagnostic. See evidence.json and
   oracle/trace.json for failure output. No threshold changed.
2. The missing Contract parser and formatter hold back parameter and
   row edits, state formatting and the Contract half of history. Rust
   supplies parsed attributes, lowered style IDs, literals and diagnostics.
3. Graph discovery and session compilation of overlays remain unavailable.
   Rust validates and publishes transactions. The retained-path request
   log handles one local metadata operation.
4. The app parameter index and complete folded values with icon homes,
   ranges and diagnostic origins are missing. Rust resolves these and
   handles JSON decoding and aggregate output.
5. exact-agent-mcp uses the library. Its 19 passing tests cannot reach
   these private main.rs modules through that import. Direct compiler
   calls also bypass the group adapter.

BLOCKERS.md gives affected ranges, percentages and diagnostics.
repro/providers.py rebuilds the five missing-provider checks.
