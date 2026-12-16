# Response to the second independent audit

The reviewer checked aa4e82d684. This response uses compiler 3214567e
and Exact3 fa6a2bcc. The two rows remain at rung 3. The 244 lines of
components.rs are complete. The 1,499 lines of lib.rs remain partial.

## F1 · First-region errors

The Rust driver now constructs a plan with a single self-owned Each
region and arm zero. It checks SiteTooDeep at regions row zero before
generating lent and owned K tests. It repeats the cycle after a node,
then checks a mismatched parent arm and its correction. Direct checks
select the site before, at and after the split. Replacing >= with >
failed test_plan_validation_0. The full check also applies this fault.

A10 dropped the guard for a sum of 2^32 sites. Format 7 caps each table
at 24 bits. A K test now uses empty and synthetic over-limit descriptors.
Removing the guard fails test_plan_site_overflow with u32 overflow.
The random campaign also found the pre-push path length check uncovered.
Child-first chains of 256 and 257 nodes now exercise that check. The
original parent-first chains exercise the cached depth check on unwind.

The reviewer already saw A1–A4 refused by the component vectors, A5 by
the full-width owner test, A7–A9 and A11 by the source and path vectors,
and A12–A13 by the package ordering and deduplication checks. Those
cases remain in the full replay.

## F2 · Pagination before validation

The first new pagination case failed on the previous K implementation
at test_plan_validation_4. For resources [0, 0, 0, 9, 1], Rust misses
key 1 and K had selected row 4. K now follows the pinned Rust probe order
2, 3, 3 and returns absence. The driver uses distinct max_pages to
identify duplicate rows. It compares 40 public lookups on eight tables,
including empty, sorted, repeated, unsorted and maximum keys. The stock
and adapter builds of replay_validate must emit identical answers.

One seeded change made the original loop continue at size one. It
timed out after 240 seconds across both stages. That receipt was rejected.
The final search bounds the number of probes by the width of the row count.
Each step replaces the size with its ceiling half, so every nonempty
u32-sized table reaches one within 32 steps.

## F3 · Detecting a Rust fallback

oracle/methods.py compares the overlay with stock Rust and independently
requires each expected method and call site. In scratch, restoring each
stock body separately failed this source check for all 40 lib.rs methods
and all six components.rs methods. These 46 substitutions were source
checks. The runtime controls build instrumented bindings and run each
omission separately. PLAN_OMIT=plan_semantics_lookup:2 now tests
module_named independently of fetch_named. The additional controls
first exposed a missing persistable probe. The probes now include
scalar and list results, both mutation-slot outcomes and frame hits
and misses. The six imported Plan substitutions also call K and
discard the answer in favor of the Rust body.

## F4 · Validity of mutation receipts

Nine previously archived results used an older compiler. All twelve
lacked parts of the dependency key. The replacement key requires the
compiler pin, implementation, compressed vectors, guards, scripts,
actual joined K including the shared and vendored sources, test text
and receipt digest. It includes the codec extraction scripts for
redecode. A changed pin, types, schema rows, vendored text, replay
scripts, guard, K implementation or receipt caused cache misses in a
scratch checkout. A path-only guard change left the component and
source receipts valid. The separately pinned shared Plan projection
keeps its own staged providers, test driver and vectors.

The campaign uses two jobs and at most 40 faults per file. Native
replay runs first and the full command adds the three-arm test.
Seed 57 hits line 9 of topology.lsrk. The remaining files use seed 1.
All twelve final receipts matched in both the working tree and a
separate copy of Plan. Of 442 faults, 435 were rejected, seven retained
the same results and none timed out. The two topology survivors repeat
work on an already completed acyclic subgraph or on the last search row.
See oracle/mutations and mutation-survivors.tsv for the individual cases.
The shared Plan projection retained its independently verified 38
refusals and two redundant guards under this pin.

## Verification

The full check passed 750 tests per arm, including 320 validation
cases, and rejected all 51 inline faults. The 60 runtime adapter
controls cover 23 binding omissions, 29 individual dispatch omissions,
six substitutions that discard K results and two original Rust test
failures. The imported Plan operations have 14 additional controls.
Both stock and overlay passed 164 exact-plan tests with three ignored
and 28 exact-plan-analysis tests. The four replay drivers, 237 lines
of public probes, 12 panic cases and eight ID cases matched. The
generated workloads still compare a million inputs each.
See evidence.json for the complete command and result record.

## Ownership, integration and cost

The lead's published rows support copies and edits during a K call.
A caller can retain Rows::to_mut() and reallocate the Vec after return.
The compiler still rejects repro/lend_rows.lsrk with LSR1002. Even a
fixed loan would leave the resizable public vector and later changes
unrepresented. Rust publishes the returned Plan, Cow, iterators and
BTreeMap. The caller interface spans other lanes. NOTES.md records
the dependency and the downstream refresh needed at integration.

The lead composes aggregate.csv from group rows. Only this group lists
these two files in coverage.csv. The nine different consumer copies in
the audit are outside this group's directory. This group has no local
vendored Base and the Plan dependency matches published snapshot 007.
The reviewer's 32,000-view measurement was 4,872 ms for K and 13 ms for
Rust. Package insertion and data deduplication can remain quadratic.
Keep shipping Rust. The new paired measurements are in research.md.

---

# Earlier audit at 57ddbe47c

The audit examined 57ddbe47c. The new checks target compiler 2f0700f0
and Exact3 fa6a2bcc. The file statuses remain conservative. Only the
coordinator assigns rung 4.

## F1 · Seven accepted changes

The first rerun with the new vectors and each fault installed exited
1 in every case. The check also applies each change separately to the
unmutated sources and requires a failing K test. A build error alone
does not satisfy that check.

| Audit fault | Inputs on both sides | First failing K case in the focused run |
|---|---|---|
| M2 | Stack lengths 0, 1, 63, 64 and 65 | test_plan_validation_132 |
| M3 | CSS hex escapes around six digits, including the separator and following digit in `\123456 1a` | test_plan_words_29 |
| M5 | Path bytes 30, 31, 32, 33, 126 and 127 | test_plan_path_25 |
| M6 | Duplicate faces and pairs differing only in maximum stretch, including 100 vs 125 | test_plan_validation_112 |
| M8 | An invalid first row at 65,536 vs a count refusal at 65,537. Real 65,535 through 65,537 row plans in probes.rs | test_plan_stack_count_order |
| M9 | Timer waits 0 through 5 at interval 100 with and without a maximum | test_plan_validation_150 |
| M10 | Use zero and slot zero walk through a shared fill. A back edge separately tests the cycle rejection | test_plan_components_87 |

The stock drivers in oracle/ generate the compressed replay sources. A
fresh run compares those bytes, appends guard cases and executes every
suite under optimized native, ASan/UBSan and Pilot. The independent
seeded campaign also covers the new redecode caller. The six surviving
edits have individual arguments in mutation-survivors.tsv.

## F2 · Duplicate coverage

The audit found components.rs and lib.rs twice, including lines 18 and
22 in the lead table. At aa1a78cb3 the lead had already moved these to
aggregate.csv. Only semantics/coverage.csv now contains the two coverage
rows. NOTES.md flags the aggregate's one extra line per file. The group
check counts newline bytes in the supplied sources.

## F3 · Public queries before validation

The new ids.rs driver passed stock Rust and failed against the old
overlay. Region 4,294,967,295 returned None and 4,294,967,294 panicked.
An explicit maximum hold slot fell through to a later slot 9. The
singleton maximum slot case also failed on the old overlay.

The two K lookups now preserve all 32 ID bits. The slot owner has a
separate presence flag. The lookup results encode absence at 2^32 and
invalid owner at 2^33. An invalid present arm index still panics at
the Rust boundary. guard_topology.lsrk and guard_lookups.lsrk check the
K values directly. ids.rs checks the Rust projections and order.

## F4 · Evidence

- Each full check seeds the files in order using kmutate, compares the
  staged K implementations with frozen vectors in each copy, verifies
  the freshly written TSV rows and checks every surviving edit against
  the ledger. The tracked TSV files are archived outputs.
- Cargo counts come from the results of both runs. The exact-plan and
  exact-plan-analysis suites must match their stock runs. Vector, panic,
  private check and chain counts come from the generators or drivers.
- bypass.py injects early returns in a scratch binding, one entry per
  experiment. It requires a changed answer or failed driver and records
  which example detected the change. It separately returns Ok(()) from
  validate_components and true from is_portable_asset_path, requiring
  the two original named Rust tests to fail. No serde derives are used.
- generated.rs compares one million inputs per entry point for paths,
  CSS names, route guard lists and static page data. It also injects
  invalid UTF-8 at the byte boundary. Failures report the input and
  iteration. The seed, totals and positive counts are in evidence.json.

## F5 · Performance, target scope and limits

The data deduplication scan and package insertion sort remain quadratic
in distinct entries. Shipping Rust stays in place. The timings and
memory limits in research.md apply only to their measured workloads.
The arena probe still fails for Wasm under the new compiler. The Node
tests cover the predicate subset. Deliberately small test arenas force
refusal and rollback. Production arenas retain their growing capacity.

## Work beyond the audited revision

The five open codec calls now use the shared K encoder, structure writer
and owned decoder. Rust projects fields and publishes the carrier. K
chooses the decoder mode, validates the candidate and owns its storage
before publication. The first header experiment returned Ok(None) for a
present maximum router where Rust returned BadReference. The adapter
now conveys presence independently. Its K writer reserves and restores
these words before decode. Probes cover each optional header ID and
precedence against WrongEntry, plus owned round trips after source
destruction, structural changes, invalid references and bytecode errors.

The lib.rs row stays partial because the host still stages the calls,
publishes Plan, Cow and typed iterators and supplies Rust declarations
and trait glue. No shipping integration or performance parity is claimed.
