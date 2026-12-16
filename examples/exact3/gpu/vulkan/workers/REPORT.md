# Vulkan workers handoff

The workers group has five complete source files and two fully replayed
test files at rung 2. An independent review confirmed those classifications.
The two corpus test files remain blocked. See AUDIT-RESPONSE.md in
the workers directory for the findings and regression checks.

| Highest rung | Rust files | Rust lines |
|---|---:|---:|
| 0 | 2 | 1,341 |
| 1 | 0 | 0 |
| 2 | 7 | 1,767 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 9 | 3,108 |

The five sources cover 1,260 lines. The kept and cache tests cover
507 lines and all 13 original cases. Both rows in the shared-type
request were already complete at rung 2. No status or rung changed.

* In ffi/pipelines.rs (426 lines), K now retains provisional pipelines
  and native outcomes by ticket until transfer or destruction. The
  compiler uses the published compile turn and context records for
  batch ordering, call telemetry and sticky loss.
* In resources/warm.rs (243 lines), K now retains pending prepared jobs
  and their module identities through dispatch or cancellation.
  A worker closure carries a compiler reference and a ticket.

The compiler owner imports the lead's four shared modules. No extension
is needed. Rust performs OS and Vulkan calls, synchronization, native
handle lifetime management and ABI conversion. A local unsafe Send
implementation covers the mutex-protected numeric compiler session
with no callback route. The lead's context owns device idle waits and
teardown. The driver comparisons use scripted responses.

## Checks

The full differential check passed in a clean Linux clone. The K-only
run passed without a Rust source tree. The repository checks passed.

* All 176 tests passed on native O3, native ASan/UBSan, Pilot and wasm32
  with 1,393 observations. Lean approved 647 of 729 sites in the native
  portable archive, leaving 82 residual. The native owner built with
  Lean without a site count.
* All 35 adapter entries rejected both skipping K and substituting the
  Rust answer after a challenged K call. Twelve early returns also
  failed as expected. The checker compared one million generated cache
  seal/open pairs, one million file reads and 78 reader fault cases.
  Four builds matched on 60 registration inputs each, including five
  matching panics in each overflow-checked build.
* The new retry vectors return -4 then 0 for kit loss and -4 twice
  after loss in the compiler. The owner retained 1,025 outstanding
  products and refused all second claims. A cross-thread test dispatched
  32 jobs, canceled 32 and rejected reuse of all 64 tickets.
* The ten sweeps on 3214567e refused 398 of 400 faults. Both changed
  units refused 40 of 40. Four unchanged results come from the audit's
  Darwin reruns and four from verified native campaigns. Both equivalent
  survivors are documented in mutation-survivors.tsv.
* The current 31 shared tests passed on all four targets. The current
  combined checker stopped on five omitted admission units. A separate
  run using the earlier lead tree at 5650b60823 and the updated workers
  built the joined native and wasm32 libraries. All 33 native harness
  tests passed against that archive and the separate compiler owner.
  All captures matched.
* The Python host fixtures passed on Linux. With Darwin selection
  simulated, the strict integration gate returned 1 and reported all
  eight invocations as not run. Native Darwin execution is unverified.
* Seven pairs of 2,048 cache seal/open operations on 4,096-byte payloads
  gave median times of 242.19 ms for Rust and 299.48 ms for K. Median
  process peak RSS was 3,088 KiB for both implementations. The shared
  host was noisy. See baseline.json for individual samples.

## Blocking results and next check

At 31a620780c the joined checker accepts the worker manifest and
stops on the admission manifest. The lead has the file list in NOTES.md.

    admission/join.txt omits ['admission/image.lsrk', 'admission/maps.lsrk', 'admission/property.lsrk', 'admission/select.lsrk', 'admission/stream.lsrk']

The integrated gate exits 1. Both the unmodified and five-file overlay
release suites returned the same failures. Each Vulkan run passed 166,
failed one and ignored 11. The failed test was
vulkan_astc_negotiation_and_compressed_zero_init_pass_validation.
The overlay recorded eight distinct successful K entries in the default
suite, all from cache, kept workers and joins.

    expected TextureCompressionAstc refusal, got: create Vulkan instance: ERROR_LAYER_NOT_PRESENT; fix: provide a Vulkan 1.1 loader and any requested layer

Both corpus builds stopped at tests/support/bake_corpus.rs:37:32.
None of the 11 pool or 15 launch tests ran.

    provide the pinned validator with EXACT_SPIRV_VAL

Both default exact-gpu-census runs passed 34 and ignored 13. No worker
call was observed. Running the ignored game_shader_parity test explicitly
failed on each tree.

    called `Result::unwrap()` on an `Err` value: "cannot run spirv-val: No such file or directory (os error 2); fix: install the pinned SPIRV-Tools 2025.1"

The host lacked the requested layer and validator. No system ICD
manifest was found. Installations are outside this lane. Run the workers
integrated gate on a qualified Vulkan host with SPIRV-Tools 2025.1 and
the requested layer. Confirm the corpus cases and dependent enter the
worker implementations before raising any rung. The lead owns the final
whole-crate overlay. The workers README, NOTES.md and evidence.json give
the build order, commands, pins and per-side results.
