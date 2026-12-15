# Design rows handoff

The integration base is 549c1a092f. The compiler pin is 335a4d4504ee
and the Rust pin is fa6a2bcc0b30. See evidence.json for full identities.

| Highest rung | Files | Physical Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 complete | 2 | 1,126 |
| 3 partial | 1 | 1,211 |
| 4 | 0 | 0 |

All three files reached rung 3. No row changed status in Update 6.
The parent projection counts 2,340 newline segments including one final
empty segment per file. The assignment counts 2,337 physical lines.

## Ownership

* control_roles.rs (575 lines) remains complete. K preserves ink by
  bits and formats warnings for negative values, signed zero, very
  large magnitudes and infinities using the existing number library.
* theme/inherit.rs (551 lines) remains complete. K retains dial
  selection, inherited omission and stable partitioning.
* theme/rows.rs (1,211 lines) remains partial. K took over payload
  interning and equality, token indexing, leaf lookup through design,
  type operand and scope stacks, font request order, site relocation
  and scheduling the prior design query. The adapter sends raw fields
  and executes provider requests. It still retains the actual syntax,
  scopes, shapes, declared fonts and bound context with the Quiet sink.
  The missing capability is one live design generation spanning scan,
  binding and preview. See NOTES.md and the small repro in BLOCKERS.md.
  The host executes canonicalize, metadata and modified time reads.

## Checks

* Before edits the default run passed on the updated compiler.
  Baseline counts are in research.md.
* The final standalone build certified 1,966/3,054 sites in Lean.
  Runtime checks remain at 1,088 sites. Rust passed 111 reference
  tests. Its 679 answer records include projections from all nine
  embedded cases, 29 new row records and 36 new float records.
* Optimized native, ASan/UBSan and Pilot agreed on 701/701 tests.
  Node passed 697/697 group Wasm exports. All 41 targeted mutations
  failed on each of the three engines.
* The seed 71 sample refused 87/88 with no timeouts. The sole
  equivalent change at diagnostics.lsrk line 167 has a proof in
  mutation-survivors.tsv. Five edited files were swept, six retained
  their results. oracle/sweep-pins.json records the per-file pins.
* The group's inventory projection passed membership, kind, path and
  size checks. The three vendored files match their source snapshots.
* The integration overlay passed 205 contract-lower and 25
  exact-core-eval stock tests. One separate retained query matched
  the original Rust output. All 29 skipped calls were rejected.
  Of the 29 witnesses, 22 failed their Rust test, one changed the
  published result and six were caught by the completion check alone.
* The repository check passed all seven budget categories, 22/22
  regression tests, issue formatting and reference validation.
* For seven paired batches of 200,000 plain places the median was
  2.066 ms in Rust and 2.457 ms in K. Combined peak RSS was 118,616 KiB.
  This measures one small ABI call. See oracle/bench.log.

## Open shared checks

The optional joined parent check exited 1 in groups.py:86 before any
build or test. The output was
`ValueError: groups/vendor/color/common.lsrk differs from shared warnings_content/vendor/color/common.lsrk`.
The failure is retained in joined.json. The two copies differ in
colour comparisons.

The parent coverage audit exited 1 at inventory.py:41 with
`AssertionError: contract/lower/src/bundled.rs`. GROUPS.tsv marks
assets done while that ledger says partial. Both shared checks remain
enabled. Historical failures and recovered runs are in research.md.
