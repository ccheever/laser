# Web sanitizer

K owns all sanitizer operations in 493 lines, plus unchanged base and
contract URL imports. The implementation is complete at rung 2, now at
any input length. The Rust shell lends bytes in parts, allocates the
returned strings and maps refusal tags. Tests and the rest of the
publisher stay in Rust.

| Rung | Files | Rust lines | Coverage |
|---|---:|---:|---|
| 0 | 2 | 2,619 | sanitize_tests.rs and llp1184_regressions.rs |
| 1 | 0 | 0 | |
| 2 | 2 | 1,328 | sanitize.rs and llp1184_web_p1.rs |
| 3 | 0 | 0 | |
| Total | 4 | 3,947 | |

## Audit response

AUDIT-RESPONSE.md answers both findings and gives the check that now
covers each.

- **F1, inputs of 2^32 bytes or more.** K now reads text in parts or as
  a head with a `u64` length.
- **F2, an adapter returning the Rust answer passed.** A poisoned
  binding build fails every K call while a flag is set, and every
  adapter entry must then panic.

Both findings reproduced before the change. The URL reexports and
custom scheme lists still go through the contract types K, which lends
one `u32` slice, so a URL or scheme list of 2^32 bytes or more still
panics there. The check records that result on every run, and
BLOCKERS.md names the owner.

## Checks on compiler update 6 (335a4d45)

The full `./check.sh` ran on `$K_PIN` 335a4d45 with Rust 1.100.1, and
evidence.json records the commands and results.

- **Lean.** Both targets pass. Each has 158 approved and 69 residual
  sites in this file, and 530 and 306 in the full graph.
- **Replay.** All 1,685 vectors and 11 private K cases pass in 32 tests
  on optimized native, ASan/UBSan and the Pilot, and in the Wasm
  replay. The escape, hook and SVG value vectors also run in parts of
  32 and 38 bytes. A K-only run with `RUST_TREE` unset passes.
- **Generated inputs.** The adapter matches Rust on 1,000,000 generated
  inputs per entry, whole and in parts of 32 to 64 bytes, and refuses
  15,625 malformed batches. All 1,125,000 poisoned calls panicked.
- **Large text.** The adapter matches Rust in 14 comparisons on one
  text of 4,294,967,360 bytes.
- **Unicode.** The two shared predicates match Rust on all 1,112,064
  scalar values.
- **Seeded faults.** All 32 targeted faults and 37 adapter seeds are
  refused: the auditor's A1, 18 early returns and 18 Rust answers.
- **Mutation sweep.** 924 of 965 faults are refused, with 0 timeouts.
  Each of the 41 survivors has an equivalence argument in
  mutation-survivors.tsv.
- **Repository.** `npm run check` passes.

The generated inputs at small part sizes found one defect in the new
code: the hook writer could hold back a tail that began inside a
scalar. It is fixed, with a K case that fails without the fix.

Eight paired samples of 2,000 script escapes on a shared host gave
median times of 6.68 ms for Rust and 37.26 ms for K, against 6.47 and
33.61 before the change. Each sample requested 7,296,000 bytes in
4,000 allocations. These results cover one workload.

## Integration and blockers

| Package | Passed | Failed | Ignored | Sanitizer calls |
|---|---:|---:|---:|---:|
| exact-static-web | 1,034 | 50 | 250 | 2,027,481 |
| exact-session-verify | 114 | 6 | 16 | 8 |
| exact-session-web | 7 | 73 | 1 | 15,814 |

All 129 failures reproduce on stock Rust at the same panic locations,
and the command exits 1. Rung 3 remains blocked by:

- upstream fixture and publication assertions;
- a retired Contract operator;
- an engine static inventory;
- browser servers that need sockets the offline lane does not have.

The assigned tests made 5,156 calls through the adapter, and all 800
of their distinct requests are in the replayed inputs. Two test files
stay at rung 0 because their failing or Rust-only cases never call the
sanitizer (BLOCKERS.md).

The `regions` and `history` groups vendor older copies of
sanitize.lsrk. NOTES.md asks the lead to refresh them before the next
joined build.
