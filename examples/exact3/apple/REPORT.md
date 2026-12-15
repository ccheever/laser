# Apple lead report

The nine ledgers account for all 47 paths and 15,921 pinned Rust lines
exactly once. There are 42 paths at rung 2 (13,775 lines) and five at
rung 0 (2,146 lines). No path claims rungs 1, 3 or 4 as its highest
evidence. Status totals are five complete source files, two replayed test
files, 35 partial files and five untouched files. Line totals describe
the original files and include their unported portions. The lead owns
46 paths. The gestures lane owns one untouched path.

The shared file was frozen at 3ea7f314d. All 33 declarations and 165
fields passed cross-module argument and return tests on native O3,
ASan/UBSan, Pilot and Wasm. The published path sets have not changed.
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
  Thirteen focused faults and all eleven K bypasses were rejected. The original four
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
  The dependent exact-apple-origin passed 28 tests and one doctest
  in each run. No test was ignored. The full check exits 1.
* The original optimized selector median for one million calls was 3.575250 ms
  for K and 3.178708 ms for Rust. The registry uses 40 bytes and the
  paired process reached 5,636,096 bytes maximum RSS on a separate run.
  At 9d7587d8 the medians were 2.897167 ms for K and 3.473542 ms
  for Rust. The repeat reversed their order and reached 5,603,328 bytes
  maximum RSS. The measurements do not establish a speedup.
* The offline npm run check passed in 16.13 seconds with 22
  regression checks, 299 LLP documents and 1,889 references. The
  checker reported zero errors and zero unchecked references.

## Additional checks

Six further groups passed 1,450 fixed projections, 43 seeded faults,
38 direct bypass checks and 72 of 72 sampled mutations. All fixed cases
ran with native O3, ASan/UBSan, Pilot and Node Wasm. The first session
sample let a missing fixture capacity guard through. Boundary inputs
now reject that change. The added generators compare one million inputs
per entry point across 12 operations. Several operations share inputs.
See the README for individual counts and each local research file for
the difference between a full Rust body and a projection.

The combined run linked ten release archives and exercised the registry,
accessibility and snapshot smoke calls. The eight lead-owned adapters
were present in the same Cargo workspace. Across the lead, snapshot
and six added groups, 2,014 K tests passed on each of the four backends.
The independent direct drivers detected 70 skipped calls. The combined
run stayed red for the two stock failures and the absent gestures check.

Two optional profiles also ran. Both versions passed five Ibex carrier
tests and three Canvas library tests, including two native input cases
and min-content measurement. The first optional drawing run found a
Python name collision in provider selection and a filter omitted the
shaping test. Both issues are fixed in the recorded comparison.

The initial window run reported a stale Plan validator after the merge.
The exact provider is refreshed at a020b0dc7. The combined check passed
the provider comparison. The window retry linked all ten archives from
its earlier inventory and reproduced only the two Swift failures. The
[per-group log](oracle/group-checks.json) records each run. Only the
session run describes the current inventory. Root checks used isolated
copies so that later edits could not change an active build.

## Blockers and handoff

* The stock Swift tree exceeds its 23,000 line ceiling by 66 lines and
  ModuleCarrier.swift contains a static var. The default check stays red.
* Gestures arrived with its own inventory in 49a000de2. It has no
  check.sh or library yet. The local motion comparison at 46a6f9f4b
  passed all 46 gesture-enabled library tests in each build. It is
  historical and excluded from coverage and aggregate test counts.
* Revision and snapshot need typed scene storage, hit resolution and
  observation serialization. The registry still projects Rust callbacks.
* Text retains typed paragraphs, native shaping and caches. Calls retains
  the engine capability map, jobs, typed codec, worker and Ibex VM.
* Canvas requires run storage, list decoding and frame ownership. Window
  requires wake and app lifetime management plus engine layout state.
* Session retains loader and exchange ownership, JSON, typed settings,
  editor wire and product-specific runtime work. The Swift-only font
  test, libc runtime and two configuration-gated test files are untouched.
* Source contracts outside the applier table inspect host code directly.

The lane's BLOCKERS.md lists reproducers. In examples/exact3/apple,
run ./check.sh after sourcing lane-env.sh. Evidence files retain the
commands, pins and outcomes. The final eight-group stock and adapted logs are saved
under LANE_ROOT/scratch/checks/session. A fresh run writes both logs to
CARGO_TARGET_DIR/apple-check. The shipping Rust source remains unchanged.
