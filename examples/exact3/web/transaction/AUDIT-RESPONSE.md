# Transaction audit response after 706f048172

The auditor confirmed tx_patch. The only accepted edit in this round
was N3 in tx_wake. The original K already starts the tail search at the
recorder head. I changed the coverage of this search and left the two
writer implementations intact.

## 1. Recorder search order

The old probe returned `status 0 failed case 0` with the search start
changed to zero. The [Rust fixtures](oracle/writers.rs) now include the
exact tail immediately followed by the head. Rust leaves both in place.
Adjacency alone is insufficient. A tail ending precisely at the head
makes the wrong replacement an empty splice. The next case adds a body
and a second tail. Rust removes the recorder from the head through the
second tail. The mutant leaves it behind. Another case separates the
first tail and head with a byte, exposing the checked subtraction.
A pair of complete adjacent recorders tests first-match behavior.

The full native probe first refused N3 at case 133, ABI status 0.
The final focused control passed with failed case 0. The [focused
edits](oracle/audit.py) failed at N3 case 23, M11 case 81 and M13 case
48, all with status 0. The old patch results M6, M8 and M10 retain their
original full-probe numbers 5, 6 and 8. A trap cannot count as a failing
case for any of these named edits.

The [generated comparison](oracle/writer_fuzz.rs) also puts the recorder
tokens into the full HTML. It compares one million prefixes directly
against both Rust strip functions. Of those, 375,000 deliberately start
with a tail before a head. It separately compares one million wake
decisions and the HTML, module, boot path and integrity on acceptance.
There were 251,098 deferrals. The one million patch calls had 463,093
successful writes. Both comparisons include refusal results.

## 2 and 3. Reproduction on the lane host

The review host lacked wasm-ld and did not finish the dependency build
in its time budget. I reran both here with compiler 3214567e49a7 and
Rust fa6a2bcc. The production build also ran with RUST_TREE pointing
at an absent path. Native and Wasm each approved 3,521 of 5,506 sites,
leaving 1,985 runtime checks. Nine vendor files match snapshot 007.
All 311 cases passed the optimized native, sanitizer and Pilot arms of
laser test, the native probe and the Wasm replay. The 20 million generated
results include the two new million-input comparisons for prefixes and
the virtualized-list predicate. The other totals are in [evidence](evidence.json).

## 4. Window gate

The generator sets the same window fact on the Rust fixture and the K
call. All 31,188 window cases declined deferral. The existing single-gate
test still isolates window mode from the other rejection conditions.

## Sweep and negative controls

The [previous evidence](audit-previous.json) has the original full-input
digest. I reproduced it on the 31a620780c export, compared each existing K
file and vendor copy byte for byte and checked that all 94 prior writer
records remain in order. The other vector files and K cases were unchanged.
Per the fleet instructions I retained 116 refused faults in 27 files
with their original pin and inputs. The additional verified_inputs field
records the migration to the new check. The old sweep did not run on
the new fixtures.

The first wake sample refused 35 of 40. I added a lookalike attribute,
the exact key without a following digit and quote, a one-digit attribute,
an empty prefix and a 513-byte prefix with a 512-byte draft. The repeat
refused 38 at the focused stage. The two remaining edits passed the full
probe and are [equivalent](mutation-survivors.tsv). All 21 possible
virtualized-list edits failed at the focused stage. Across retained and
new results that is 175 refused, two equivalent and no timeouts. The
[ledger](oracle/mutation-results.json) records the sites. The full check
verified those digests and reused the recorded results.

The new [Plan query](virtualized.lsrk) decides the node, property and id
match in K. The first adapter build used a Rust iterator form unavailable
on Rows and failed with E0277. Using the pinned type's iter method fixed
the build. The comparison uses the original Rust predicate with a small
row fixture and the real enum values. Of a million generated plans,
242,070 had a virtualized list. This is one part of tx_opt. Static keeps,
provider tables and route assembly keep that file partial.

## Size limits

The adapter checks growth on retries and saturates at u32::MAX. Tests
exercise both sides of the final doubling and the refusal at the limit
without allocating multi-gigabyte buffers. Independent chunks cannot
preserve recorder or hook matching across a cut. Fields or combined
drafts that exceed the u32 interface remain a limitation. See the lane
BLOCKERS.md for the reproducer. No equivalence is claimed beyond that
interface.

## Current adapter comparison

The [gate](oracle/adapter/gate.py) uses the same test commands and
requires the target inventory, failure names and panic sites to match
the pristine controls. Restoring each of six original modules or
altering any of 65 call sites failed the overlay check. Generating
each of 33 variants with one original Rust entry restored also failed
before Rust compilation. These are structural checks. Separately, all
55 visited K calls were suppressed in individual runs of the unchanged
test binaries. The receipt check caught every omission. Thirty-three
skips left the original Rust assertions green. Replacing each of five
WebFile answers after a successful ABI call caused a failed test or
changed publication.

The assigned suites passed 25 tests, and exact-web-bake passed seven.
Both routes runs had 86 passes, five failures and 21 ignored, code 101.
The names and panic sites matched. Cargo's failures remain failures.

The [first clean run](audit-recorder-first.json) at d99419365e exited
1. Pristine Rust had 1,041 passes and 43 failures across 88 targets.
The adapted build had 1,040 passes and 44 failures. Both ignored 250.
The sole additional failure was every_mechanism_and_pair_publishes at
web/tests/mechanism_matrix.rs line 208. The diagnostic was TextColor
BadColor on dynamic-property+design-mode. The [earlier audit](audit-first.json)
saw the same failure in stock Rust on nontext-input+design-token.
I repeated the unchanged adapted binary on that test alone and it
passed, with 73 mechanisms, 2,628 pairs and 6,486 documents. The
isolated repeat exercised 23 K entries. This shows variation. It does
not determine the cause of the first mismatch.

The [clean repeat](evidence.json) at 9713016521 exited 0. Both whole
runs reported 1,041 passes, 43 failures and 250 ignored across 88 targets.
Both passed the matrix. Both Cargo statuses were 101. Names, locations,
inventories and counts matched, including the five route failures.
The assigned, bake and negative controls reproduced. The two clean
exports produced identical rung 1 and rung 2 records. The check code and
production inputs were identical. The intervening commits added the
separate Plan benchmark, results and documentation.

These controls establish a matching failure set on the repeat. Neither
Rust suite is green. No rung 3 row is claimed. The [coverage table](coverage.csv)
keeps tx_patch and tx_wake at rung 2 within the documented ABI, four
source rows partial at rung 2, and two test rows replayed at rung 1.

# Earlier response before 706f048172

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
failure or trap cannot satisfy that check. That version of the default ran both steps.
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

The [repeat](audit-previous.json) exited 0 on the same compiler, mutation inputs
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
