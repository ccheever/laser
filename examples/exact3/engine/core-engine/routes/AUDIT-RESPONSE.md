# Routes audit response

The independent review was of the earlier two complete files and one
partial file. The current lane claims rung 2 for the same six paths.
The later routing changes and the fixes here have no independent verdict.
No original Rust source or test was edited.

## 1. Inspected detail at the outlet (m6)

Added test_ce_routes_detail_is_outlet to oracle/guards_test.lsrk. With
an inert parent, the front pane's own walk is skipped. When the detail
is the outlet, entering the front pane again would incorrectly return
Press 4. The expected result is no guard. When the detail is the front
pane the same control is reachable. The reviewer’s skip=0 mutation
failed this test on the three native arms. The normal check now seeds
it as audit_m6.lsrk and verifies the failing test name. The other seven
audit mutations were already caught in the review.

## 2. Source of the live selector (F1)

The test-only projection again uses the pinned Rust selector and
BTreeSet membership. The product path uses ce_routes_covered and
ce_routes_mounts. The original portable scroll test passed unmodified.
Returning an empty answer independently from either binding failed
a_scrolls_answer_is_the_whole_rule_over_the_live_scene. Both trials are
now required alongside the other ten runtime controls.

oracle/entries.py separately enumerates the installed functions in the
three modules. The reviewed manifest pins the functions and their direct
K calls. For each changed entry, the check changes the installed source
and runs cargo check on routes-k. Its build script must refuse that
specific entry. An unchanged build must succeed before and after the
trials. Both the targeted and full runs caught 119 of 119 substitutions.

| Substitution | Entries |
|---|---:|
| Original covered selector in place of its adapter (F1) | 1 |
| Adapter followed by the pinned Rust body as the answer | 65 |
| Early return in a helper without a stock equivalent | 53 |

These are build-time source checks. They run before type checking the
substituted engine bodies, some of which refer to removed Rust storage.
The twelve runtime controls and the comparisons against Rust measure
behavior separately. The manifest includes cfg-gated functions. Updating
an installed function requires review of its manifest row.

## 3. Missing and overlapping roots (L2 to L4)

Before editing dialogs.lsrk, each new root vector failed on native
optimized, ASan/UBSan and Pilot. The old traversal exhausted a single
row budget across all roots. ce_routes_lookup now walks each root in
order, skips missing positions and resets its cycle bound for each walk.
The stack is reused. Later numbered matches replace earlier ones.

| Roots on the three-row chain | Rust node | K node |
|---|---:|---:|
| L2 [1, 0] | 300 | 300 |
| L3 [1, 1] | 300 | 300 |
| L4 [1, 2] | 300 | 300 |

oracle/dialog_edges.rs runs the original Rust lookup loop extracted from
the pin with reader fixtures, comparing six root lists against K dispatch.
It includes 64 walks of one root and an all-missing list. The K vectors
also check child order, missing children, cycles and exact scratch space.
The first new sweep found three survivors. The child cases and a pending
show for a different target now refuse all three.

## 4. Resolved slots missing from the reader

test_ce_routes_stale_pair failed before the change. The bridge now sends
zero for a number without a slot and u32::MAX for a resolved slot absent
from the reader. A reader position indexes an eight-word row, so it
cannot equal that sentinel. Only an unresolved pair triggers the key
scan. A stale outlet gives no guard. A stale front omits that walk and
leaves the detail and outlet eligible. The comparison extracts the pinned
find_active_back_guard method and compares 111 combinations including
disabled controls and m6. These are reader-level reproductions. They do
not establish which stale states a running engine can construct.

## 5. Quadratic performance debt

The algorithms still have quadratic worst cases. In reverse order
ce_routes_covered shifts the entire sorted prefix at each insertion.
Its later-entry search can also scan the suffix. ce_routes_mounts moves
the prefix even though it finds the insertion point by binary search.
The Rust selector sorts and uses a BTreeMap. The Rust mount reference
collects a BTreeSet. All outputs matched.

| Reverse-order workload | Rust ms | K ms |
|---|---:|---:|
| 2,000 selector entries | 0.058 | 3.086 |
| 20,000 selector entries | 0.563 | 280.984 |
| 10,000 mount slots | 0.072 | 67.022 |
| 100,000 mount slots | 2.963 | 5,941.402 |

Run ./check.sh bench. oracle/bench.txt contains the single scaling
samples and six alternating small-input pairs per order. The shared
host and the deliberately reversed inputs limit extrapolation.

## 6. Check runtime and mutation provenance

From a clean checkout of d9e378a229 with a fresh Rust copy and existing
Cargo cache, ./check.sh finished in 28 min 21 s. This exceeds the
15-minute guidance. Machine load differed from the audit. The check
preserves the stock comparison and reports both contract build failures
without claiming rung 3.

The check overlaps the independent K fault trials with Rust comparisons.
It preserves the full test graph for each seeded fault. The check verifies
the recorded sweeps by digest separately from these live trials.

This pass reran kmutate on dialogs, guards, spelling and reader. Of 160
changes, 159 were refused. At a workspace length of 16 the header fits
but neither store can write its first string, so the remaining spelling
mutation has the same result. The spelling sweep therefore exits nonzero.
The explanation is retained in mutation-survivors.tsv. No timeout counts
as a refusal.

| Recorded compiler | Implementations | Refused | Seeded |
|---|---:|---:|---:|
| 3214567e49 | 9 | 350 | 360 |
| 335a4d4504 | 8 | 311 | 313 |

The older runs retain their own pin. I reconstructed the input digests
for unchanged runs from their named fixtures. Each digest includes the
implementation, its own tests and vectors, the recorded compiler and all
vendored files. The check verifies the output digest separately and
matches each survivor by file, line and exact change. The shared command,
visit and cache updates preceded this audit response.

## Additional checks and limits

The vendor check compared all 40 files, including both base files
against snapshot 007. No routes entry appeared in STALE-BASE.tsv.
The bridge caps workspace growth at u32::MAX and grows packet output
loans independently. The native campaign exercises the last partial
doubling without allocating gigabytes. Long URL and refusal rendering
uses K on byte chunks and decodes once at the end. Tests include
multibyte boundaries, NULs, empty fields and a 1.2 MB URL.

Whole scene tables, intern pools and the external route and canonical
providers still require an addressable graph of u32 offsets. A graph
or contiguous provider input larger than that range has no verified
parity. The chunked renderer does not change those provider interfaces.
Geometry consumes raw float bits but returns integers. The fence trials
include sequence wraparound. The adapter has no serde parser.

## Final verification

Compiler 3214567e49 approved 431 Lean sites with 236 residual checks
on each architecture. The standalone run with RUST_TREE unset and the
full check both passed 130 group tests and six provider tests on all
four arms. All 26 targeted K trials and twelve runtime controls failed
as expected. The full check reproduced the named m6 failure alone.

All 34 assigned Rust cases, the dialog-order and development probes,
and 41 worker cases passed. With contract excluded the engine passed
248 tests with six ignored. The stock contract and full adapted engine
each had the same E0063 at core-link/tests/fixtures/body.expr:1:1,
where the Links initializer lacks clipboard. evidence.json records
passed=false and verified_rung=2. The state, windows and routes join
passed. The full join still has two CeProjection declarations outside
routes. BLOCKERS.md and NOTES.md give the integration details.
