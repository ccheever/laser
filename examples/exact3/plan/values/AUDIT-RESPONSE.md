# Response to the independent values audit

The audit at d45a2a5d3 confirmed all four native rung 3 rows. The
reviewer's 134 inputs produced no Rust/K difference. The three missed
behaviors needed tests. The implementation already gave Rust's answers.

## G1 · Duplicate coverage

Per the coordinator and R6, count only this group's coverage.csv for
these four paths. I checked every K path and counted the Rust files with
wc -l. The group has 85 lines of mismatch, 223 of page, 344 of shared and
1032 of value. The bridge is included for mismatch, shared and value.
I clarified the native scope, Rust projections and page Wasm coverage.

The parent table at d45a2a5d3 still has four duplicates. Only the lead
can edit it. The “For the lead” entry in BLOCKERS.md requests deletion
of those rows and correction of the regeneration step. To check the
handoff, compare the rust_path columns of both CSVs after integration.
Their intersection must be empty.

## G2 · Stale Lean counts

The joined lead files changed. Both the Rust-free build and full check
verify the current joins and record the compiler pin and binary digest.
The full check compares its fresh scratch receipt with the committed
one, reports count and digest changes, and fails on a stale compiler
revision. The published receipt comes from the full check.

| Join | Lean approved / total | Residual checks |
| --- | ---: | ---: |
| Page native and page wasm32, each | 158 / 213 | 55 |
| Wire | 482 / 647 | 165 |
| Values and imported, each | 1038 / 1408 | 370 |

## G3 · Observable sharing and numeric equality

The full check regenerates the committed bytes with the original Rust
library, runs them in K and requires each targeted edit to fail a named
test. A compiler failure alone cannot satisfy this check.

| Audit edit | New Rust oracle and K replay | Required failure |
| --- | --- | --- |
| P5, reject sharing at 32 | Lists and records with 31, 32 and 33 items following 63 warmups. Check streaming decode, exact node allowance and one node short. | fault_object_boundary in codec |
| P6, reject sharing at 24 | 100 equal strings at 14, 15, 23, 24 and 25 bytes. Compare occurrences 63, 64, 65 and 100 with streaming and exact bounded decode. | fault_string_boundary in codec |
| P11, compare number bits | All 121 ordered pairs of 11 numbers including both zeros, ±1, least subnormal, largest finite value, infinities and three NaNs. | fault_number_equality in equality |
| P13, shift the string table index twice | Adjacent slots 3913 and 3912 for collision-test-0187 and collision-test-0063. Repeat the first after inserting the second. | fault_string_slot in codec |

The 29 new codec cases and all earlier sharing probes compare Rust
identity and strong counts. Equality compares the Rust Value result.
Raw encoding still preserves all payload bits. Separate three-arm
`laser test --target=native64 --json` runs on the generated faulty
files all exited 1. P5 failed one of 12 codec batches, P6 failed two
of 12, P11 failed the equality batch and P13 failed one of 12.

## G4 · Freestanding wasm32

Reproduced the compiler failure on the shared, wire and full joins.
Each exits 1 at the first LaserArena parameter in the writer. The
five-line repro/arena_wasm.lsrk removes all plan dependencies and
fails at arena construction. The generated C lacks LaserArena and
the init, push and drop declarations. BLOCKERS.md gives commands and
diagnostics. The compiler is outside this lane. A fixed-size store
would change the contract. Only page and scalar operations have Wasm
evidence, with 290 page cases checked by Node.

## G5 · Mutation sampling in the gate

The default ./check.sh runs oracle/sample.py over every entry in order
and the K owner. It stages the lead dependencies and private numeric
copies under the target directory. The plan runner tests K against all
12 fixture sets and the controls. The numeric runner uses 186 tests
from the pinned snapshot. Both runners operate on the mutated copies.
The check requires exact per-file counts, exact identities and nonempty
reasons for equivalent edits. A timeout, missing report or unexpected
survivor fails the run. See oracle/kmutate.tsv, mutation-survivors.tsv
and the mutations section of evidence.json.

The first run exposed a stalled free-list mutant. I stopped that run
and removed an inner wall-clock timeout that could disguise a timeout
as a refusal. The replacement checks progress with a visit limit on
each generated loop in mutation replay only. Reversing the free-list
guard, suppressing cursor pop in encode and removing child descent in
shape each independently failed the visit check. The unchanged runner
passed. Production code and the three-arm tests have no such limit.

## G6 · Numeric snapshot

Refreshed vendor/num/records.lsrk including NumSegment. Also refreshed
piece.lsrk and utf8.lsrk for the numeric tests. All ten files match the
published snapshot at d45a2a5d3 byte for byte. From this directory run

```sh
for f in vendor/num/*.lsrk; do cmp "$f" "../../num/${f##*/}" || exit 1; done
```

The check copies the linked modules directly from this group. The
numeric tests need no generated declaration or sibling checkout.

## Verification

The clean archive of 50e066b87 passed ./check.sh build with no Rust
source configured and ./check.sh with the pinned Rust tree. It matched
5062 vectors, passed 75 tests per arm, rejected 53 targeted faults
and reached all 162 group functions. All 709 sampled edits were
accounted for across 21 files, with 695 refusals, 14 equivalent edits
and zero timeouts. Cargo passed 170 tests with three existing ignores.
The gate warned about the previous receipt. I replaced it with the
verified scratch result. The archive's 873 files were unchanged.
