# Response to the independent plan texts audit

The three assigned files retain rung 3. See [coverage.csv](coverage.csv)
and the [gate evidence](evidence.json). The code and schema findings
belong to other groups.

## F-T1 · Lookup before table validation

I captured the Rust answers before changing K. The table named `en`
has keys `c, a, b, a, d` with values `C, A, B, A2, D`. Looking up
`b` in that table returned `B` in K and no value in Rust. The first
run with 84 new operation 8 vectors passed 86 of 89 tests. The failures
were `test_plan_texts_8_10`, `_11` and `_12` on optimized native,
ASan/UBSan and Pilot.

[plan_texts_lookup](locales.lsrk) now follows the pinned Rust
binary_search_by. It advances the base on equality, shrinks the search
width by its floor half, then checks the final candidate. For that
table the midpoint probes are b, a, d. The final a fails equality.
Rust does not specify the outcome on unsorted input. This match is
specific to the pin.

[unvalidated_tables](oracle/harvest.rs) reads a builder before finish.
Seven table layouts include duplicate runs, empty and singleton tables,
and unsorted keys. Six queries run against the named locale and a
missing locale that falls back to it. The audit gave the count of 28
requested locales. These two cases exercise both routes to its sole
table. The gate also changes equality handling and restores early
return as two separate faults.

## F-T2 · Callback work

Previously each call serialized the prefix of replies and restarted
the scan. [plan_texts_next](strings.lsrk) now takes a five-word
cursor, the same immutable pattern and the last reply length or an
absence marker. K validates the pattern once and advances through
syntax, escaped literals and byte charges until the next name, error
or end. A missing reply charges the original placeholder. The host
invokes each requested callback once and copies an answer only after
K accepts it. K renders once into an exact-size destination.
[Compiled messages](message.lsrk) select a pattern in K before using
the same cursor. Operation 26 has 72 Rust vectors. The capture observes
branch choice by evaluating a clone with distinct literal arm bodies.

The work is linear in pattern, supplied bytes and result size, apart
from callback work. The transport retains replies and uses u32 slice
lengths. Repeated manual submission of growing prefixes to the old
capture operations 4 or 16 would still rescan them. Neither Rust
adapter uses that protocol for callback discovery.

* [K replay](oracle/replay.lsrk) checks the cursor against every
  captured operation 4 prefix, including stop decisions and the
  final byte budget. It also tries invalid state sizes and offsets.
* [The instrumented probe](oracle/capacity.c) requires exactly one
  piece visit for each of 20,000 adjacent names, with no arena
  appends during callback discovery.
* [The client](oracle/const_client.rs) checks 44 full renders of
  20,000 alternating names, including UTF-8 expansion and absent
  values, plus a compiled match of that size. Smaller cases check
  that callbacks stop at the first error or over-budget piece.

The clean archive client completed the 44 fills in 209,187 µs of wall
time on macOS Arm64 and checked 880,000 callbacks. This is a local
regression measurement with a debug Rust test client and release K.
The original report gives CPU time on a different harness. No
cross-host speedup or Rust parity follows from the two times.

## F-E1 · Evidence and mutations

I reran against the merged lead files in a Git archive of e31c23c2c.
The checkpoint includes the K changes, Rust captures, adapter, tests
and mutation table. The [runner](oracle/check.py) now hashes the whole
join and each of types, entry, reader, writer, debug and pool. It takes
the compiler commit from the environment, hashes the executable,
queries rustc and uses Cargo's compiler-artifact filenames. There are
406 implementation declarations and 504 with replay. Native Lean
approved 778 of 1,186 sites and left 408 residual checks.

The K-only run with the Rust tree unset passed 94 tests on each of
three arms. Both native libraries matched 1,643 captured answers and
the Rust whitespace predicate on 1,112,064 Unicode scalars. The
capacity probe visited all 94 group functions and checked 25,274
single append refusals with an untouched destination and retry.
All 52 hand-seeded changes failed tests. With the K adapter the original
suites passed 164 exact-plan tests (three ignored) and 25 exact-core-eval
tests. All nine additional client tests passed.

The independent audit rejected all ten of its texts mutations. I ran
kmutate on each implementation file. Two mutations of the dispatch
error check survived because the outer reader still refused. A new
private test requires immediate refusal and an empty private writer.
One import mutation survived because a truncated payload masked a
bad tag. Two complete invalid messages now isolate the discriminants.
Both affected files then rejected all 40 changes each. Of the 400
sampled mutations, 396 were refused. The [four survivors](mutation-survivors.tsv)
explain why their behavior is equivalent.

From this directory with the [documented environment](README.md),
`./check.sh k-only` replays K, `./check.sh` regenerates the Rust
capture and tests integration, and `./check.sh faults` reruns kmutate
and checks [the table](mutation-results.tsv). Elapsed seconds are
excluded from the comparison. The normal gate records table digests
and checks the source lines, counts and explanations, separately
from the faults run. The [separate archive run](mutation-evidence.json)
matched all 400 rows with zero timeouts. The normal gate records
`reran: false` and the faults run records `reran: true`.

## Coverage ownership

The three rows here contain 324, 673 and 294 Rust lines by wc -l.
The lead's aggregate still repeats all three with an extra line
each at d45a2a5d3. Only the lead can remove those copies. I recorded
the exact paths in [BLOCKERS.md](BLOCKERS.md). Count the assigned
rows once. This group makes no claim for the whole-plan build,
cross-platform timing parity or adoption.
