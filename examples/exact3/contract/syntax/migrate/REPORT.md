# Migration group

| Highest rung | Source files | Test files | Rust lines |
| --- | ---: | ---: | ---: |
| 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 |
| 2 | 0 | 0 | 0 |
| 3 | 2 | 1 | 1,481 |
| 4 | 0 | 0 | 0 |

The 773 source lines are complete and the 708 test lines are replayed.
The [ledger](coverage.csv) covers only migrate. No open group blocker.

* The [evidence](evidence.json) records 528 approved and 511 residual
  sites for the focused migration module.
* All 29 migration tests supplied 132 calls. The stock library and
  adapter also agreed on a million generated inputs per public entry.
  All 443 K tests passed on optimized native, forced checks with
  sanitizers, and Pilot. Both Wasm modules passed 440 vector checks.
* All 16 sampled mutations and six binding bypasses were refused.
* Unmodified Cargo tests passed through both replacement modules,
  with 167 in contract-syntax and 205 in contract-lower.
* The [benchmark](bench.json) includes Rust sibling services. Median
  time was 104.20 µs per call for Rust and 112.26 µs through the adapter.
  Median process peak RSS was 4,816,896 and 4,669,440 bytes respectively.
  The samples do not establish parity.

The formatter has yet to land. The adapter forwards the other groups'
operations to the stock parser, lexer, formatter and origin routines.
[Research notes](research.md) preserve the initial active-name failures,
the warm-up binding error, mutation gaps, the repository gate timeout
and the successful individual checks. The [group handoff](NOTES.md)
lists the interfaces needed by the joined caller.
