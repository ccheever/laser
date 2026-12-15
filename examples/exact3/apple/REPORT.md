# Apple lead report

The lane owns ten of the 47 published Apple paths. Its seven original
paths account for 805 Rust lines. Snapshot adds three paths and 1,619
lines. At differential rung 2 there are three complete sources, five
partial rows and two replayed test files. Partial rows include a test file
with a gesture path still in Rust. No row reached rung 3 or 4. The other
37 paths and 13,497 lines are assigned to the seven coordinated groups
and have no coverage claim from this lane.

The shared file was frozen at 3ea7f314d. All 33 declarations and 165
fields passed cross-module argument and return tests on native O3,
ASan/UBSan, Pilot and Wasm. The published assignments have not changed.
The current compiler is 9d7587d8, with Exact3 fa6a2bcc and rustc 1.100.1
on macOS arm64. All reference sources and tests are unchanged.

## Checks

* The three original release libraries passed Lean, with 1,136 approved sites and
  710 residual sites. All 48 provider files matched their originals,
  including base snapshot 006.
* 351 Rust observations matched. All 322 tests passed on native O3,
  ASan/UBSan with checks and Pilot. Node ran all 322 tests including both arena paths.
  The persistent native owner driver passed 298 assertions.
* The snapshot library also passed Lean, with 315 approved and 463
  residual sites. The expanded harness has 246 stock observations
  and 242 test functions including the private loan checks. All ran
  on O3, ASan/UBSan, Pilot and Wasm. Stock and adapted vectors matched.
  Thirteen focused faults and all eleven K bypasses were rejected. Four
  archives link together. The combined smoke exercises the registry,
  accessibility and snapshot presentation. The native and admission
  profile passed all eleven snapshot-related tests unchanged and adapted.
  Per-file mutation reruns rejected 64 of 65 faults. One equivalent
  child-search bound is documented in snapshot/mutation-survivors.tsv.
* One million generated wire plans matched the stock public result,
  including rejection text. Of these 33,227 passed, 52,412 needed seek
  and 914,361 were rejected by decoding.
* The default check refused 13 individual seeds, six extra decoder
  challenges and all 21 adapter bypasses. A separate kmutate sample of
  nine implementation files refused 209 of 216 faults after follow-up.
  The seven equivalent survivors have individual explanations.
* Stock and joint adapter runs each passed 73 Apple tests, including all
  three roles cases and the Swift reader, and failed the same two tests.
  The real dependent exact-apple-origin passed 28 tests and one doctest
  in each run. No test was ignored. The full check exits 1.
* The original optimized selector median for one million calls was 3.575250 ms
  for K and 3.178708 ms for Rust. The registry uses 40 bytes and the
  paired process reached 5,636,096 bytes maximum RSS on a separate run.
  At 9d7587d8 the medians were 2.897167 ms for K and 3.473542 ms
  for Rust. The repeat reversed their order and reached 5,603,328 bytes
  maximum RSS. The measurements do not establish a speedup.
* After earlier 60-second timeouts, all four repository checks passed
  separately and `npm run check` passed in 49.67 seconds. The gate
  covered 22 regressions and 1,840 references with zero errors and
  zero unchecked.

## Blockers and handoff

1. At the reference pin, applier_and_swift_stay_within_their_ceilings
   reports `Swift has 23066 lines, ceiling 23000`.
2. The source_limits_and_session_ownership_hold test reports
   `apple/native-views/ModuleCarrier.swift contains process state: static var`.
   These two stock failures block rung 3.
3. Snapshot still needs typed scene storage, side validation, full
   hit resolution and JSON ownership in K. The adapter lends vectors
   and ABI buffers. Foreign gesture behavior belongs to the gestures
   group, so the snapshot test file has partial coverage.
4. The live scene store and typed revision loans still belong to Rust.
   The K scene lane has no equivalent typed array provider. The host
   projects the C registry, calls engine functions and formats PlanError.
   Captured, product, no_std and Android builds have no integration claim.
5. The coordinator assigns the seven open groups from GROUPS.tsv.
   Keep shipping Rust. Recheck all groups together after integration and
   resolution of the two pinned Swift contracts.

See examples/exact3/apple for PLAN.md, GROUPS.tsv, README.md, coverage.csv,
research.md, evidence.json, combined-evidence.json and snapshot/.
The mutation samples and equivalent-fault explanations are local to each group.
The lane root BLOCKERS.md has compiler output and a minimal reproducer.
The full Cargo logs are stock.log and adapted.log under
CARGO_TARGET_DIR/apple-check. Run ./check.sh from the Apple directory
with RUST_TREE pointing to the pinned Exact3 copy and the lane environment
sourced. The smaller ./check.sh differential omits the two crate-wide Cargo suites.
