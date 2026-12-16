# Windows group handoff

## Progress

Seven source files, 4,293 physical Rust lines. All have differential
evidence. No test paths are assigned here. [coverage.csv](coverage.csv)
counts each Rust path once.

| Rung | Status | Files | Physical Rust lines |
|---|---|---:|---:|
| 2 | Complete | 2 | 162 |
| 2 | Partial | 5 | 4,131 |
| 0, 1, 3 and 4 | All | 0 | 0 |

Only generations.rs and nodes.rs are complete. The latter emits a
wrapper description, ordered fields and synthetic key. Host Node and
Value conversion is in the adapter. The partial line count measures
the size of the remaining files. It gives no estimate of the number
of lines already replaced inside them.

## Evidence

* The oracle compares 959 Rust records. Fifteen K tests cover those
  records, refusal and internal state. The optimized native build,
  native ASan/UBSan, Pilot and wasm32 run the same tests.
* The normal check rejects 21 explicit K mutations. Independent
  kmutate samples across all 13 implementation files rejected 81 of
  82 changes. One is equivalent under the nonempty-band invariant.
  See [mutation-survivors.tsv](mutation-survivors.tsv).
* Native checks detected 37 skipped generated bindings. Eleven skips
  were also tested through the Rust wrappers with the original
  fixture outputs. The remaining partial adapters need complete
  callback and publication controls.
* The parent coverage validator passed. The joined source verified
  with 9,925 of 17,165 sites Lean-certified. This number covers the
  entire landed graph. The check keeps 7,240 residual sites guarded.
* [baseline.json](baseline.json) contains seven alternating pairs
  measuring a million generation increments. Median Rust and K times
  were 2.14 and 3.91 ms, with 1,671,168 bytes of peak RSS recorded
  for both. This excludes tree operations.

| Cargo package | Stock pass | Adapted pass | Failed in both | Ignored in both |
|---|---:|---:|---:|---:|
| exact-core-plan | 457 | 457 | 1 | 0 |
| exact-engine-origin | 177 | 177 | 0 | 2 |

The comparison covers 637 named outcomes. Both Cargo commands exit
101. Both emit the same census bytes and the same failure.

    test app_and_declared_fixture_plans ... FAILED
    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    error: test failed, to rerun pass `-p exact-core-plan --test census`

## Blockers and next work

1. The pin includes the frame and web-fixture/routes/appearance app
   plans absent from its ledger. Upstream needs to resolve the corpus
   or ledger. Neither was modified. Rung 3 remains blocked.
2. List placement needs persistent typed item, context and candidate
   instance handles shared with the row provider.
3. Invalidation needs real graph owner and write resolution and
   transactional revival of measured rows and reader counts.
4. Render needs the live template, expression scope, style and panel
   callbacks and typed traps from the region provider.
5. Forest installation needs live window and subscription handles
   committed with tab selection and the outer core Turn.
6. Feedback needs live frame and port reads, journaled measurement,
   layout settlement and event dispatch in the session.

[NOTES.md](NOTES.md) defines the required loans and the protocols for
the two owners. [research.md](research.md) records the test fixtures,
weak evidence, initial failures, mutation work and cost limitations.

## Repository and link checks

The lead's joined projection produced both prefixed owner archives.
Forcing both complete archives into the same native link succeeded
and the linked executable returned zero. The Cargo overlay separately
exercises their generated bindings.

`npm run check` passed all seven budget categories, 22 of 22 caps
regression tests and issue formatting. Both attempts exited 1 with
the following output.

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

The reference validator was also run on its own with `python3 -B ref-check`.
It passed with 337 LLP documents, 2,305 references in 60,933 files,
zero errors and zero unchecked references. The gate timeout is unchanged.
