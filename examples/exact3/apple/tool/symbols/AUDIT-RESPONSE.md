# Apple ledger audit response

The audit of 74a884c05 confirmed the three rows in coverage.csv at rung 2.
The original K returned the same results as optimized Rust for both
reported examples. The gaps were in the tests.

## F1. Wrapping totals

The Rust harness records the two-symbol map with sizes u64::MAX and 2
and a five-byte executable. The expected ledger charges one byte to
object:a.o and four to headers-alignment-and-linkedit. The same test
covers adding zero and one, with both small and maximum executable
sizes. Other vectors cover aggregation into one Swift component, the
two measured totals, executable bytes, unread bytes, all three held
roles and the three table columns. Cargo optimizes only the reference
package with release overflow behavior in the vector build. Integration
uses the original workspace settings.

The generator now mixes repeated symbols and maximum-size ledgers into
the million-case comparison. The directed check changes each of the
twelve wrapping additions to checked addition independently, including
M6 in map.lsrk.

## F2. Table width

The Rust oracle builds public Held rows, including the reported name
ü with three owned bytes. The table vectors compare every byte for
ASCII, combining marks, multibyte characters and names of 15, 16 and 17
scalars. Generated public reports also carry non-ASCII names. The M7
mutation counts every byte as a column. It must fail the Wasm replay.

## F3. Aggregate rows

The three group rows already match the audit. The lead owns aggregate.csv.
Using the lead's combined.aggregate with copies of the manifests in scratch
produced 274 distinct rows and the correct three ledger statuses. NOTES.md
requests that the lead regenerate the shared file. No shared file changed.

## F4. Separate runs

The default check records whether it ran the automatic sweep, integration
and joined build in that invocation. The separate summaries retain their
own commands. Use `./check.sh all` for a single run of every gate.
A stale source digest still fails the check. Directed mutations must
compile and fail a named Wasm test before the digest check runs.

## Other mutations

The audit found M5 equivalent at the public grammar entry. A private K
probe now checks the identifier reader directly on a split and a complete
two-byte character. The directed check removes that boundary check.
The lane sweep also exposed ignored key and ceiling write failures. The
new capacity probes check both failures and the exact-fit boundary.

## Reproduced refusals

Both retained faults were also run in independent scratch copies with
`./check.sh mutant`. That command runs the committed vectors with no
source identity gate. M6 failed with `Error: laser_test_vector_533` on
u64::MAX plus one. Vector 542 contains the exact plus-two reproduction.
M7 failed with `Error: laser_test_vector_413` on ü. The unchanged program
passed all 620 checks on Wasm and the three native arms. A separate
git archive of symbols and types.lsrk passed the 620 native checks
with RUST_TREE pointing to an absent directory.

The fresh per-file sweep refused 134 of 136 seeded changes. The two
equivalent changes are listed in mutation-survivors.tsv. The 20-byte
decimal array fits any u64. A live symbol cannot produce the reserved
unowned ledger key, so insertion and replacement agree for that key.
All twelve sampled ledger faults failed, including the two allocation
faults accepted in the earlier pass.

The generated run compared 16 operations one million times each.
All 42 directed faults and 14 adapter bypasses were rejected. Integration
passed the 19 ledger tests, 12 additional Apple tool tests and 128
dependent tests. The wider library still fails its Swift ceiling.
See REPORT.md and integration.json for the original failure output and
the separate baseline launch failure. Rung 3 remains unclaimed.
