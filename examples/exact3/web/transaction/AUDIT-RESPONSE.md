# Response to the transaction audit

The reviewer found four untested edits and no wrong K output on the
original programs. I reproduced the four survivors with the old vectors
before changing the generators. The same experiment covered the suffix
check classified as equivalent by the reviewer. All five modified copies
then returned status zero and failed case zero from the old probe.

## Findings 1–4 and the extra URL guard

[Patch inputs](oracle/patch.py) now change the matching loop and tail
anchors along with the arguments. That makes Rust finish the rewrite
in both plain and graph mode. [Wake inputs](oracle/writers.rs) use the
reference's trimmed verification script. The committed answers are
the pinned Rust output in [patch.tsv](oracle/patch.tsv) and
[writers.jsonl](oracle/writers.jsonl).

| Finding | Boundary or rewrite now covered | First failing case in the edited native probe |
|---|---|---:|
| 1, M6 | Empty mount, one byte and a longer mount select the scroll-frame clause | 5 |
| 2, M8 | Empty removal, one byte and longer removals select the guarded tail | 6 |
| 3, M10 | One byte short, exact loop prefix, prefix with a body and brace-only bodies select the fallback or trimmed body | 8 |
| 4, M13 | Absent, one and two copies verify removal of exactly the first occurrence, including boot bytes, path and integrity | 151 |
| M11 | A direct URL call with a valid path, bad prefix, bad suffix, short path and short output | 231 |

Run `bash check.sh probe` for the positive control, then
`python3 -B oracle/audit.py`. The latter edits private copies. It requires
a successful ABI call with a nonzero failing case for each edit. A build
failure or trap cannot satisfy that check. The default runs both steps.
The million-input writer comparisons also draw on the new patch rows
and add verification scripts, empty strings, escaped controls, Unicode
and a map with 2,000 generated keys to the wake workload.

## Finding 5. Fresh mutations

The history file and retention logic are gone. [seeds.py](oracle/seeds.py)
hashes the compiler pin, all group K, every vendor path and its bytes,
join order, shared types and WebFile sources, the runner, tests and vectors.
The hash must stay stable during the run. Each implementation gets a
fresh kmutate control and seed 1. The two audited writers get twelve
edits each and the other implementations four each. These are samples.
The final sweep refused 128 of 128 edits in all 28 implementations
with no timeout. Each mutation faces the optimized native replay. Only unmodified K runs
the full generated Rust comparison. An earlier lazy_files mutation
accepted failure to insert a document. The one-byte arena case in
[lazy_files_tests.lsrk](oracle/lazy_files_tests.lsrk) now detects it.

## Finding 6. Integration gate

The check runs offline locked Cargo tests on pristine Rust and on the
overlay in separate workspaces. [gate.py](oracle/adapter/gate.py) compares
the routes and whole-suite commands, target inventories, totals, ignored
and filtered counts, failed test names and panic locations. It requires
matching exit codes and completed targets. The focused and bake suites
must pass outright. The control cannot excuse an empty suite, a new
failure, a moved panic, a missing result or a Cargo build error.

The first parser also treated browser stderr about missing playwright-core
as a Cargo error. I stopped that attempt and added this case to the gate
self-test. Cargo diagnostics outside the harness results still fail the
check. The evidence preserves the raw results of both runs. A match
establishes the absence of a new failure in this comparison. It does
not establish clean rung 3 coverage.

## Finding 7. Reproduction

The [reproduction commands](README.md#reproduction) need the tools and
the two trees from the environment. The K-only build also ran with a
missing Rust path. The default ran from an export of the committed group,
shared modules and published base snapshots. All nine vendored base
files match snapshot 007. The two production targets each reported 3,518
approved and 1,985 residual sites. The 300 cases ran on optimized native,
sanitized native, Pilot, the native ABI probe and Wasm. The generated
comparisons cover 18 million results. This is the lane's rerun. It does
not change what the independent reviewer was able to finish.

## Other observations

The adapter checks u32 lengths, offset sums and growth at the ABI limit.
The writer comparison checks that arithmetic without allocating 4 GiB.
On ordinary inputs the generated binding and Rust still exchange borrowed
slices. Rust presents sorted integrity pairs. K writes the boot file into
the shared map. Inputs outside the u32 ABI remain outside this claim.
The adapter checks receipts after calls because some original assertions
pass when an entry is skipped. The two complete rows rely on direct
Rust comparisons for their rung 2 status. [Coverage](coverage.csv) names
the remaining provider work on each partial row.

## First full control comparison

The [first complete run](audit-first.json) exited 1. The adapted build
had 1,041 passes, 43 failures and 250 ignored. Stock Rust had 1,040
passes, 44 failures and 250 ignored. Each ran 88 targets. Every failure
in the adapted build had a matching name and panic site in stock Rust.
The one difference was a **stock-only** failure at
`mechanism_matrix.rs:208:5`, in `every_mechanism_and_pair_publishes`.
The assertion reported a TextColor BadColor diagnostic for
`nontext-input+design-token`. Rerunning the same stock test executable
gave the same assertion for `modal-command+design-mode`. The adapted
test passed. I retained the strict equality check and repeated the full
run. The five routes failures matched in both builds.

## Unchanged repeat

The [repeat](evidence.json) exited 0 on the same compiler, mutation inputs
and production digest. Its entire rung 2 record matches the first run.
Both stock and adapted builds passed the matrix test. All 25 assigned
cases and seven bake cases passed. The routes and whole suites had the
following identical results on both builds.

| Suite | Passed | Failed | Ignored | Cargo exit |
|---|---:|---:|---:|---:|
| Routes | 86 | 5 | 21 | 101 |
| Whole web, 88 targets | 1,041 | 43 | 250 | 101 |

The gate compared every failing test name and panic location. I also
compared first message lines after normalizing random temporary directory
names. They matched for both suites. There are no new failures in this
comparison. The Rust failures and variability of the earlier matrix
result remain open. No row was promoted to rung 3.

The adapter refused six restored Rust modules and 64 changed call sites.
All 54 visited K bindings were tested with an omission. Receipts caught
32 omissions that passed the original assertions. Replacing the return
value after each of five WebFile calls either changed the publication
or failed the test. Section timings and integrated costs are recorded
in [research.md](research.md#audit-pass-on-3214567e).
