# Render-core records handoff

The assigned files have differential evidence at rung 2. Integration
is blocked. Keep the Rust implementation in production.

| Highest rung | Sources | Tests | Physical lines |
|---|---:|---:|---:|
| 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 |
| 2 | 4 | 6 | 3,527 |
| 3 | 0 | 0 | 0 |
| 4 | 0 | 0 | 0 |

Four partial sources cover 1,662 lines. Five replayed test files cover
1,631 lines. The partial unit/reaches.rs accounts for 234 lines.
These are the brief's physical counts. No source is complete.

K now handles entity chains, record fields, pose-order decisions, scope
reference trees, clip slots and span cuts, counted membership, counted
pipeline validation and draw requests. The Rust adapter and oracle are
excluded from ported code. README.md indexes the ownership boundary.

## Checks

* 782 Rust vectors and 27 passing tests per configuration on optimized
  native, native ASan/UBSan, Pilot and Wasm. 54/54 named faults refused.
  The 240-edit sample refused 237 and left three equivalent mutations.
* Lean approved 229/374 sites per target with 145 residual checks.
  The full join approved 2,273/3,059 with 786 residual checks per target.
* Debug stock and adapter each passed 499 render-core tests with one
  failure and eight ignored. Dependent exact-game-2d passed 236 with
  two ignored. Three ignored counted tests passed separately, including
  native GPU readback. The four normal and seeded frame files matched.
* 45/45 independent ABI bypasses caused an originally passing case to
  fail. The controls test reachability. The differential and K mutations
  check computed results.
* Repository checks passed, including 22 cap tests and the reference scan.
* The counted-index benchmark matched all 21 measured digests. Median
  K time was 15.75% above stock and 508.01% above flat pairs. Its
  explicit buffers used 49,152 bytes for nodes and 8,192 for packed
  pairs plus a 72-byte header. See research.md and paired-current.csv.

## Failures and next steps

The standalone ./check.sh returns failure and saves integration_attempt
in evidence.json. No changes were made to upstream tests.

1. Both debug builds fail every_test_file_is_registered at
   tests/suite/registered.rs:12. The required Bun 1.4.5 is absent.
   The command reports `Os { code: 2, kind: NotFound, message: "No such file or directory" }`.
2. Release Store assertions in tests/unit/reaches.rs expect 1,152 bytes.
   Stock fails lines 225 and 233 with 1,168. The adapter passes 225
   and fails 233 with 1,008. The layout contract needs upstream review.
3. The lead manifest stops on `AssertionError: game/render-core/src/faults.rs`
   because 237 physical lines appear as 238 in the inventory. The scoped
   driver validates its ten paths then builds the unmodified production
   join in scratch. Reconcile the conventions before root publication.
4. records.rs still needs an issued producer epoch, owner and scope
   tokens, instance claims, retained map and queue owners. The joined
   ABI cannot store an Arena in a shared value. records/seams.rs needs
   pose-use changes carrying the subscribed index and a spatial observer
   interface. clip.rs needs device and wake callbacks. counted.rs needs
   an admitted pipeline book and the filter and ordinary-pass interface.
   K rejects stored functions and exported function parameters. NOTES.md
   requests the lead interfaces. The lane BLOCKERS.md has reproducers.

Recheck the full suite when the tools, contract and providers are ready.
Release layout and workspace registration are independent of the remaining
ownership work. No shipping or performance parity claim is made.
