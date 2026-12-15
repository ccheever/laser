# Response to the independent audit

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
