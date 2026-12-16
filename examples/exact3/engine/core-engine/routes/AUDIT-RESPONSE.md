# Routes audit response at 31a620780c

The second independent review confirmed all three production files as
complete and all three test files as replayed at rung 2. That is 1,651
production lines and 3,041 test lines. Only the coordinator can change
the independent review rung. The six paths and statuses in coverage.csv
still agree with the audit. No application or original test was edited.

## Finding 1. The copied canonical provider was out of date

After merging the integration branch, I reproduced the assertion at
oracle/providers.py on vendor/core-route/declarations.lsrk. I copied
the owner's declarations.lsrk, order and ten changed location files
from engine/core-route. Its dependency list also added base text and
the location index, input and hooks. The check keeps the byte comparison
and builds through declarations in the new order. It verifies all
44 vendor files, including all three base copies against snapshot 007.
The refreshed input.lsrk ends with a blank line, as in its owner.
Git's whitespace check reports that line. Trimming it would break the
byte comparison.

The new codec includes loc_query_fits and the kept-query-key request.
oracle/query_limits.lsrk tests the actual capacity predicate extracted
from that provider. A payload of 1,431,655,764 bytes fits with path
length one and fails with length two. Another byte of payload is too
large even with an empty path. The probe tests the arithmetic without
allocating gigabytes. The review found no wrong URL. No separate
claim is made that the engine reaches the kept-key host request.

## Finding 2. Modal and inspector group saturation (m1)

oracle/routing_test.lsrk now checks ce_routes_group, the group field of
ce_routes_entry for a modal root and the result of detaching through
ce_routes_place_inspector. The expected values follow the pinned
saturating increment and checked u32 conversion.

| Visit | Expected group |
|---:|---:|
| 4,294,967,292 | 4,294,967,293 |
| 4,294,967,293 | 4,294,967,294 |
| 4,294,967,294 | 4,294,967,295 |
| 4,294,967,295 | 4,294,967,295 |
| 4,294,967,296 | 4,294,967,295 |

Changing the cutoff from 4294967294 to 4294967293 failed
test_ce_routes_group_saturation on optimized native, ASan/UBSan and
Pilot. The other 130 tests passed. The full check requires this specific
failure for audit_m1.lsrk and the prior outlet failure for audit_m6.lsrk.
The reviewer had already observed a refusal for each of the other seven
mutations in this round.

## Finding 3. Routing decisions need runtime controls

oracle/integration.py installs the same eight test-only Cargo probes
from oracle/decisions.rs beside the stock and adapted routing module
in disposable copies. Their plan fixtures come from routing_tests.rs
and layout_env_1245.rs. The tests call the actual engine methods.
All eight must pass on both engines before their fault results count.
During development the stock engine rejected my expectation that
replacement could change a one-visit stack's root. The test now checks
the unchanged URL after replace and the new URL after reset.

Each negative trial changes exactly one binding's result and skips its
K call. Cargo must report exactly one failed test, with the expected
name. A compilation failure earns no credit. The ten new controls all
failed as required in the targeted run.

| Export | Constant | Required failing Cargo test |
|---|---|---|
| ce_routes_crossed | false | split_crossing_uses_the_declared_width |
| ce_routes_regular | false | width_class_changes_at_the_compact_limit |
| ce_routes_outlet | false | outlet_walk_keeps_the_fallback_without_a_back_control |
| ce_routes_geometry | 0 | geometry_uses_the_host_width_without_a_fold |
| ce_routes_declared | false | a_declared_home_stack_spells_its_location |
| ce_routes_orders | 0 | the_first_tab_owns_the_first_visit |
| ce_routes_turn | 0 | reset_commits_the_requested_item |
| ce_routes_command_kind | 5 | reset_commits_the_requested_item |
| ce_post_back_fenced | 0 | a_queued_back_preserves_its_fence |
| ce_routes_fences | true | a_queued_back_preserves_its_fence |

These supplement the twelve prior runtime controls. The separate
build-time check still tests each changed adapter function against
the reviewed manifest. Its guard now remains in the scratch dependency
for the normal integration builds and negative-control builds.

## Finding 4. Eight older compiler pins

I reran covered, cursor, diagnostic, names, navigation, packet, routing
and selection with compiler 3214567e49. oracle/mutations.sh uses
kmutate --fast with a maximum of 40 faults and two jobs. The fixed K
vectors rejected 302 changes, so only 11 packet mutations needed the
Rust probe. That probe rejected nine. The unchanged programs passed.

The packet command returned nonzero for two surviving mutations. At
line 112 the output cursor ignores the invalid bit. At line 223 the
next test still sees sticky workspace exhaustion. These match the
recorded explanations by file, line and exact change in
mutation-survivors.tsv. No timeout counted as a refusal.

| Sweeps on 3214567e49 | Implementations | Refused | Seeded |
|---|---:|---:|---:|
| Refreshed | 8 | 311 | 313 |
| Retained | 9 | 350 | 360 |
| Total | 17 | 661 | 673 |

The nine unchanged current-compiler sweeps keep their original result
and input digests. None joins the canonical provider. To reproduce their
original all-vendor key, oracle/prior-canonical.tsv records the old
canonical file hashes only. The new sweeps hash the new vendor files
and separately bind their runner scripts and joined fallback sources.
The current provider check reads the live copies for every build.
There is no remaining sweep credited to 335a4d4504.

## Current verification

The first full rerun stopped after the new exact-name assertion
found that the previous Cargo filter for dialog order used a prefix.
The expected test did fail. I replaced the filter with its complete
name and verified all 22 names against the Rust definitions. A fresh
checkout of 191086d1b5 then ran ./check.sh in 18 min 4 s with a new
scratch Rust copy and an existing Cargo cache. The vendor check stayed
enabled. No stage from the earlier incomplete run supplied evidence.

* Lean approved 431 sites with 236 residual checks on native64 and
  wasm32. The 131 group tests and six provider tests passed under
  optimized native, ASan/UBSan, Pilot and wasm32. A separate build
  without RUST_TREE passed too.
* The portable and native harvests reproduced 47,001 and 44,642
  observations and matched captured.json exactly. All 27 targeted
  faults were refused. The million-case comparisons, packet_probe,
  reader, book, batches and query-capacity stages passed.
* The build guard refused 119 substitutions. All eight additional
  Cargo probes passed against each implementation. Each of the 22
  constant returns caused exactly the named test to fail.
* All 34 assigned Rust cases, the dialog-order and development probes,
  and 41 worker cases passed. Excluding contract, the engine passed
  248 tests with six ignored. Both the stock contract build and the
  full adapted engine report only E0063 at the pinned core-link
  fixture, where the Links initializer lacks clipboard. evidence.json
  records passed=false and verified_rung=2.
* The merged inventory passed. Both the 75-input dependency graph and
  the full 258-input engine graph checked with zero diagnostics. The
  old CeProjection collision is resolved.


# First audit response at 836fb904d5 (historical)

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
