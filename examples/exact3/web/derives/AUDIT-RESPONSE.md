# Web derives audit response

## Round two at 31a620780c

The reviewer confirmed three partial source rows at rung 2 and six test
rows at rung 1. All eleven injected faults failed the reviewer's tests.
The independent inputs showed no wrong production answer. The following
changes address reproducibility, a weak guard, capacity and scaling.

### F1 · Joined build

The old join duplicated the expressions group's dependency selection.
It retained a walk import after inlining the walk and omitted
stdlib_length. The [new join](oracle/join.py) calls the provider's
recipe from the same checkout. That recipe stages the view and base
modules, supplies the active walk and index, removes the corresponding
import and includes the stdlib text operations. Derives adds its own
entries, the facts payloads and the active numeric test once. Both
stages record the SHA-256 of their actual joined source. Snapshot 007
is still current. The vendored text matches by content.

On compiler 3214567e, the standalone and joined release builds passed
on native and wasm32. Lean approved 671 sites with 436 residual in
the core and 2,507 with 1,395 residual in the join on each target.
Both wasm modules passed 13,447 calls. The joined tests also checked
55 cases, six omitted answers and six replacements. Five view operations
each matched one million Rust projections. The stock crate regenerated
107 answers. [K-only replay](oracle/k-replay.json) and the [full
run](evidence.json) distinguish these stages from the Cargo gate.

### F2 · Bounded checks and mutation provenance

The ordinary check calls [receipt verification](oracle/receipts.py).
It checks the pin, production and vendored K, the shared type module,
the vectors, the fast and fallback test sources and the result files.
It verifies each surviving change by the hash of the exact edited
source and requires an [explanation](mutation-survivors.tsv).
A scratch copy rejected separate edits to 11 dependencies or records,
as well as a different compiler pin. No full sweep runs on a cache hit.

Only inputs and visit changed. The [driver](oracle/mutate.py) used
kmutate with --fast, seed 11, --max 40, --jobs 2 and a 90-second
per-stage budget. The [fast command](oracle/trial.py) compiled the
copied file with its required helpers and replayed its own fixed Rust
vectors and limit cases. The fallback checked the full standalone wasm
replay and the private refusal image. It never rebuilt Rust generators
per fault.

| Receipt | Direct refusals | Same returned answer | Timeout |
|---|---:|---:|---:|
| [inputs](oracle/sweeps/inputs.json) | 36 | 3 | 1 |
| [visit](oracle/sweeps/visit.json) | 39 | 1 | 0 |

The two fast stages refused 19 and 21 changes respectively. One edit
at inputs.lsrk line 177 changes the loop bound to include lo equal to
n. The resulting empty merge writes lo back unchanged. It timed out
in both stages. This is recorded separately from direct refusals.
[The progress probe](oracle/progress.py) witnesses entry to this
empty range on a 33-row test before it can stall. It also observes
that the threshold edit at line 23 sends 32 entries through the arena
path. Their returned order and count agree, but scratch use changes.
The probe passed on native, ASan/UBSan and Pilot.

I recomputed all 4,042 source edit hashes against an archive of
63eab31dde using [the edit enumerator](oracle/triage.py) and checked
the final test digests in mutation-sweep.json. All matched. That sweep
and the former 252-edit routine sample describe the earlier revision.
The [archive manifest](oracle/sweeps/archive.json) keeps their original
records separate from the changed-file receipts. It also retains the
three unchanged linked source sweeps, 245 refusals. No counts from
different sweeps are added to claim coverage.

### F3 · Sensitivity and credential choice

Two more [Rust cases](oracle/audit.rs) exercise a mixed-case transaction
amount and a near miss followed by a transaction currency on a second
site. The original and both new cases fail when the sensitivity argument
changes from 1-credential to credential. The check records all three
test names and requires at least three failures. The unmodified replay
passed all 687 vectors and eight additional checks on each arm.
All 19 targeted controls, 35 individual wasm skips and 68 refusal-image
calls passed their checks.

### Additional cost and capacity findings

* [Input ordering](inputs.lsrk) uses stable bottom-up merges above 32
  values. This bounds the number of comparisons by O(n log n) and uses
  two temporary u32 arrays per large call. The test retains the first
  index of each equal value. The [benchmark](baseline.csv) now includes
  40,000 descending names, with output equality checked before timing.
* The [field adapter](oracle/adapter/field.rs) passes large strings in
  UTF-8 pieces. K retains a bounded token prefix across calls. The
  [generator](oracle/generated.rs) compares split inputs with Rust
  and checks invalid UTF-8. The [linked probe](oracle/reference.rs)
  exercises a real one-MiB boundary. No physical four-GiB allocation
  was required or tested.
* [Leaf emission](oracle/adapter/emit.rs) retries capacity refusal on
  both success and diagnostic paths. Growth saturates at u32::MAX.
  The generator compares both outcomes with Rust and checks growth
  around 2^31 without allocating that storage. [Limit tests](oracle/limits.mjs)
  cover exact and short buffers, invalid rows and split tokens.
  Other single-slice plan and publication interfaces still have u32
  lengths. The table keeps all three rows partial.

### Integrated verification

I edited the shell wrapper during the first full check. Bash read a
partial trailing command and exited 1 after Python wrote the results.
I repeated `env -u LANE_ROOT ./check.sh check` with the wrapper unchanged
throughout. The [saved comparison](evidence.json) passed again, with
no unmatched runs. Both doctests passed. I separately verified the
saved traces and recomputed the comparison from the recorded results.

The 17 assigned cases and five probes passed. The linked library
passed 460 tests and ignored 117. Across 86 integration targets,
stock and linked each passed 585, failed 43 and ignored 133. The 43
failure names matched each other and the lead's stock transcript.
Both routes runs passed 86, failed five and ignored 21. The five
panic sites and first lines matched. The raw suites remain red.
[Research notes](research.md) describe the failures and an earlier
window discrepancy that did not recur in either full comparison.

All four exports matched stock byte for byte. Across nine optimized
[publication pairs](publication.csv) per workload, the median linked
time divided by stock time was 1.057 for modal and 0.975 for state
inputs. Both ranges crossed one. The leaf helper and descending
inputs were slower in every pair. Keep shipping Rust.

## Earlier audit regressions

### F2 · Input order

The [Rust oracle](oracle/audit.rs) sorts and deduplicates spans with
a BTreeSet. The audit's three strings, including the empty string,
capital dotted I and trailing tab, must yield indices 1, 0, 2. The
output starts poisoned, so a missing shift cannot reuse a zero.
The replay includes duplicates and nonadjacent insertions. The
[generator](oracle/generated.rs) varies lengths, order and duplicates.
The negative replay disables the insertion loop. The exact input also
runs on [wasm](oracle/audit.mjs).

### F3 · Resource fields and graph value edges

The pinned Rust helper supplies version, pending, failed and failure
answers, including opcodes 43 and 44. The [graph fixtures](oracle/graph.rs)
separate a seeded frame from a clean vertex and an outer capture in both
walks. The negative replays drop the pending branch and force each
outcome of the frame choice. [Graph tests](oracle/edges.mjs) also cover
stack underflow, cycles, jumps, short circuits, callbacks, sends,
stores, operand arities and the distinction between control and data.

### F4 · Classification of non-string values

The input with kind 1, row [0, 2, 0, 0], empty text and credential 0
must return site 0 and set its mask byte. A strict greater-than test
fails this replay. Prop 3, select elements, credential mode and
multiple sites have separate cases. The linked adapter now feeds the
live finite alternatives to K. [Table tests](oracle/tables.mjs) cover
each kind and property in both modes. A direct private helper test in
[bounds.lsrk](oracle/bounds.lsrk) also checks ASCII Z, which is absent
from the private keywords and therefore invisible in the public test.
