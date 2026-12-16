# Forma watch lane

Experimental and incomplete. Keep shipping Rust. The implementation
covers six K files and 738 lines, excluding shared and vendored files.
The [coverage ledger](coverage.csv) uses the brief's physical line counts.

| Rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 5 | 2,010 | Test files remain uncredited |
| 1 | 3 | 1,933 | Partial source files |
| 2–4 | 0 | 0 | No whole-row differential or integration claim |

## Results

* Current joined static library passed Lean with 662 of 1,049 sites
  approved. The remaining 387 checks stay at runtime.
* Before extracting the shared capacity check, all 25 replay tests passed
  on native O3, ASan/UBSan, Pilot and wasm32. The Rust probes matched
  160 checker events, nine scanner and 41 retention vectors, 13 filesystem
  snapshots and one million each of row values, retention values and
  metadata stamps. The [evidence](evidence.json) keeps the old and current
  source hashes separate.
* Name and checker sweeps rejected 40 of 40 sampled faults each. The
  first walk sweep rejected 36 of 40. Three survivors involved the
  maximum length and one wrote an unwanted prefix. The revised guard
  and two-byte test await replay. The scrub sweep was interrupted.
  Retention and fingerprint sweeps are pending.
* Stock and the initial checker/name adapter each passed 47 assigned
  integration cases and nine embedded tests. The expanded adapter and
  per-test trace were staged but have no successful integrated run.
* Debug stock stopped its integration binary on stack overflow. The
  optimized stock run passed 2,274 Contract tests, failed 117 and
  ignored two. Eight exact-agent-mcp tests passed before the eval
  executable stalled. See [stock excerpts](oracle/stock.json).
* The initial paired scanner baseline has a median K/Rust ratio of 1.36.
  The result is noisy. See [research](research.md) for memory costs,
  limitations and the open panel seats.

## Remaining work and blockers

1. The host stopped launching native programs. A new K replay was
   invalidated on timeout. Separate Laser, rustc and Node version probes
   timed out as well. Stalled processes from this lane were stopped.
   The npm gate gave no output before termination. Run ./check.sh and
   the repository gate when native launches work again.
2. The session still uses Rust path and value interning, channels and
   worker scheduling. The walk needs live graph loads, design parsing,
   complete retention serialization and params and slot generations.
   Scrubs need the server's snapshot leases, synthetic plan, package,
   row and slot checks, compilation and response construction. See
   [handoff](NOTES.md) and [blockers](BLOCKERS.md).
3. The server and params groups have only assignment ledgers at this
   revision. Several limit cases call the library directly and never
   invoke a watch module. A passing CLI filter cannot count those cases
   as K replay. The stock suite also prevents a green rung 3 gate.
