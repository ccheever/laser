# Apple lead report

The seven lead files, 805 Rust lines, reached differential rung 2. There
are three complete source rows, two partial source rows and two replayed
test rows. No lead row is at rung 0, 1, 3 or 4. The entire crate remains
open. The eight other groups in GROUPS.tsv own the other 40 files and
15,116 lines. They are ready for coordinator assignment and have no
coverage claim from this lane.

The shared file was frozen at 3ea7f314d. The plan assigns every path in
the brief once. A local fetch and merge found the integration branch up
to date. The final run used compiler 2f0700f0, Exact3 fa6a2bcc and rustc
1.100.1 on macOS arm64. The source tree and tests are unchanged.

## Checks

* Three release libraries passed Lean, with 1,136 approved sites and
  710 residual sites. All 48 provider files matched their originals,
  including base snapshot 006.
* 351 Rust observations matched. All 322 tests passed on native O3,
  ASan/UBSan with checks and Pilot. Node ran all 308 arena-free tests.
  The persistent native owner driver passed 298 assertions.
* One million generated wire plans matched the stock public result,
  including rejection text. Of these 33,227 passed, 52,412 needed seek
  and 914,361 were rejected by decoding.
* The default check refused 13 individual seeds, six extra decoder
  challenges and all 21 adapter bypasses. A separate kmutate sample of
  nine implementation files refused 209 of 216 faults after follow-up.
  The seven equivalent survivors have individual explanations.
* Both stock and adapted runs passed 73 Apple tests, including all
  three roles cases and the Swift reader, and failed the same two tests.
  The real dependent exact-apple-origin passed 28 tests and one doctest
  in each run. No test was ignored. The full check exits 1.
* The optimized selector median for one million calls was 3.575250 ms
  for K and 3.178708 ms for Rust. The registry uses 40 bytes and the
  paired process reached 5,636,096 bytes maximum RSS on a separate run.
  The samples are noisy. No performance parity claim.
* The combined npm check hit its 60-second limit twice during reference
  validation. All four commands passed separately, including 22 regression
  tests and 1,707 references with zero errors and zero unchecked.

## Blockers and handoff

1. At the reference pin, applier_and_swift_stay_within_their_ceilings
   reports `Swift has 23066 lines, ceiling 23000`.
2. The source_limits_and_session_ownership_hold test reports
   `apple/native-views/ModuleCarrier.swift contains process state: static var`.
   These two stock failures block rung 3.
3. The Wasm backend emits `use of undeclared identifier 'LaserArena'`.
   The cursor and admitted decoder run natively and under Pilot. Native
   macOS tests use the system linker because lld rejects the installed SDK.
4. The live scene store and typed revision loans still belong to Rust.
   The K scene lane has no equivalent typed array provider. The host
   projects the C registry, calls engine functions and formats PlanError.
   Captured, product, no_std and Android builds have no integration claim.
5. The other groups and crate-wide integration remain with the coordinator.
   Keep shipping Rust. Recheck all groups together after integration and
   resolution of the two pinned Swift contracts.

See examples/exact3/apple for PLAN.md, GROUPS.tsv, README.md, coverage.csv,
research.md, oracle/mutations.tsv, mutation-survivors.tsv and evidence.json.
The lane root BLOCKERS.md has compiler output and a minimal reproducer.
The full Cargo logs are stock.log and adapted.log under
CARGO_TARGET_DIR/apple-check. Run ./check.sh from the Apple directory
with RUST_TREE pointing to the pinned Exact3 copy and the lane environment
sourced. The smaller ./check.sh differential omits the two Cargo suites.
