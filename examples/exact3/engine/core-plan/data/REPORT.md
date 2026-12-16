# Session data lane

All five assigned source paths have partial K implementations. They
account for 2,195 physical Rust lines. The row counts measure files
with tested behavior. No entire source or Rust test file is claimed.

| Highest rung | Partial files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 5 | 2,195 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The five rows cover graph, Book and queue decisions (869 lines),
delivery and retained regions (466), route guards (396), scheduling
and the native journal (118), and terminal carry selection (346).
The implementation is 860 lines of production K excluding vendors.
See README.md and coverage.csv for the limits of each row.

## Verification

The baseline uses Exact3 fa6a2bcc, rustc 1.100.1 and compiler 3214567e.
The standalone native build has 245 of 379 checks approved by Lean
and 134 remaining checks. The ordinary owner and a 16-byte write
arena variant passed independent native tests. The five Rust
fixture probes and the extracted address function produced 620
expected answers and one type table. All 46 batches passed on the
optimized and sanitizer builds, Pilot and Node wasm32.

All 62 final sampled faults across eight production files were
refused. The initial sample had nine misses and an expanded source
sample exposed one more. The original reports and final samples are
under oracle/sample and oracle/mutations. The differential harness
also tests targeted changes. The two sets overlap. The samples and
fixture harvest are incomplete.

The address baseline ran nine alternating pairs of one million
operations with matching checksums. Combined peak RSS was 1,638,400
bytes. See baseline.json for individual timings. The host was busy
and the test measures an isolated operation including the ABI.

## Blockers

The stock census fails before any K substitution. A prior adapted
run reproduced its ledger byte for byte. The updated integration
is in progress. See BLOCKERS.md for the compiler diagnostics and
the unresolved Book, graph, value identity, callback and plan
lifetime requirements. The lead needs to coordinate those interfaces
with the providers before session ownership can transfer.
