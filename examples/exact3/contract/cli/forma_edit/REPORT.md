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

The compiler is 335a4d45 (Update 6), the Rust toolchain is 1.100.1,
and the reference remains fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
Both adapters run in disposable scratch trees. No original compiler,
Exact3 source file or test was edited.

## Audit response

The five missed mutations now fail paired boundary cases. An additional
comparison reproduced a difference for an empty value with a key beyond
the end of its line. K now clamps the column to the byte length. The K
planner also owns typed work-list storage and ordering for Contract files,
placed rows, named edits, restores and deferred missing-target refusals.
Rust still supplies payloads, syntax traversal, expression tags, lowered
IDs, JSON values and number display, formatting and compile approval.
Only the combined adapter uses the K design provider.

## Verification

* The stock capture and group adapter each passed 82 assigned cases.
  The nine Rust boundary probes passed. The capture observed 339 calls
  including probes and 64 distinct operation packets.
* A detached export with no Rust checkout and fresh caches passed 379
  group cases and 64 provider cases on optimized native, sanitized native,
  Pilot and Wasm in Node. Lean approved 1,167 of 1,800 group production
  sites and 673 of 1,435 design sites. Residual checks stay enabled.
* The line, operation and wire sweeps each matched Rust on one million
  generated inputs. The operation parser accepted 319,498 and rejected
  680,502. Compound border names now exercise the side-priority rule.
  The design sweep accepted 266,246 inputs and refused 733,754. It
  matched Rust on 11,694 edit comparisons and 11,694 reversions.
* All 27 directed mutations failed a named test. The seed-6 sample rejected
  212 of 216 changes, twelve samples for each production file. The four
  equivalent changes are explained in mutation-survivors.tsv. See
  AUDIT-RESPONSE.md for individual findings and checks.
* Nine benchmark pairs measured 80,000 literal conversions per sample.
  Median times were 10.661 ms for Rust and 6.185 ms for K. Peak backing
  was 32 bytes and 80 bytes respectively. Paired RSS was 2,457,600 bytes.
* The repository check passed. All ten coverage paths occur only once
  across the port. Each vendored base file matches snapshot 006.

## Runtime coverage

Both adapters returned the same 37 probe answers as Rust. Of the 32
group bypasses, 16 changed an answer and 16 failed a test. With the
design provider linked, 17 changed an answer and 19 failed a test. In the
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
The planner received 317 successful calls from 76 cases. The assigned
cases also reached operation processing and metadata queries. The
individual row-edit bindings were exercised by differential probes only. No test file claims full replay.
See oracle/trace.json for each case and symbol.

The full ./check.sh run took 21 minutes 48 seconds with warm caches.
It returned 2 for the reproduced Rust baseline. Both evidence.json and
oracle/trace.json have empty failed_steps. The assigned cases and all
broader comparisons have identical named status multisets. This leaves
the package gate below rung 3.

## Remaining blockers

1. Stock Rust, the group adapter and the combined provider each
   recorded 1,813 passed, 82 failed and one ignored. The named results
   matched with multiplicity and each Cargo exit was 101. All three
   runs reported a stack overflow and failed the compile_cost, it,
   llp1248_wave1, pages, ported and vnext targets. The notes app ceiling
   was 33,762,858 instructions. Stock used 34,200,527, the group
   34,064,036 and the combined build 33,994,575. The separate Forma
   runs all passed 409 and failed the grouped SVG-only icon case and
   the missing-token diagnostic. No thresholds were changed.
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
