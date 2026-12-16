# Vulkan workers handoff

The workers group has five complete source files and two fully replayed
test files at rung 2. The two corpus test files are blocked. The lane
claims no live device integration or independent review.

| Highest rung | Rust files | Rust lines |
|---|---:|---:|
| 0 | 2 | 1,341 |
| 1 | 0 | 0 |
| 2 | 7 | 1,767 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 9 | 3,108 |

The five sources cover 1,260 lines. The kept and cache tests cover
507 lines and all 13 original cases. The new compiler owner handles
tickets, pending jobs, completion order, overlap, timing, warming deals,
turns and loss. Launch cleanup supports repeated end and transfer after
collection. Rust supplies OS and Vulkan calls, synchronization, native
handle lifetimes, opaque thread identities and ABI conversion. A local
unsafe Send impl is restricted to the mutex-protected numeric compiler
session with no callback route. The driver comparisons are scripted.

## Checks

* The workers differential check passed. All 170 tests passed on native
  O3, native ASan/UBSan, Pilot and wasm32 with 1,391 observations. The
  native portable archive had 634 of 714 sites approved by Lean, with
  80 residual. The native owner built with Lean without a site count.
* The check compared one million generated cache pairs and 78 file
  reader cases. It rejected 12 successful binding bypasses. The changed
  sources refused 160 of 160 mutations. The four unchanged campaigns
  retained 158 of 160 refusals on their original pin. The two equivalent
  survivors are documented in mutation-survivors.tsv.
* The scratch joined build passed for native and wasm32. Its 31 shared
  tests passed in all four executions. Another 30 native harness tests
  passed when linked against the joined archive and the separate compiler
  owner. The committed captures matched.
* Seven pairs of 2,048 cache seal/open operations on 4,096-byte payloads
  gave median times of 220.99 ms for Rust and 154.50 ms for K. Median
  process peak RSS was 3,052 KiB and 3,048 KiB respectively. The shared
  host was noisy. See baseline.json for individual samples.

## Blocking results and next check

The integrated gate exits 1. Both the unmodified and five-file overlay
release suites returned the same failures. Each Vulkan run passed 166,
failed one and ignored 11. The failed test was
vulkan_astc_negotiation_and_compressed_zero_init_pass_validation.
The overlay recorded seven distinct successful K entries in the default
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
