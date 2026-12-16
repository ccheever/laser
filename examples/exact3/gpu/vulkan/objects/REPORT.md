# Vulkan objects report

The seven assigned paths total 2,717 Rust lines. Two source files now
have complete K logic at differential coverage. Three source files remain
partial. Neither Rust test support file has a full replay. Line counts
are whole-file sizes.

| Highest rung | Rust files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 2 | 581 | Untouched test support |
| 1 | 0 | 0 | |
| 2 | 2 | 219 | Complete |
| 2 | 3 | 1,917 | Partial |
| 3 | 0 | 0 | Blocked |
| 4 | 0 | 0 | Coordinator only |

## Changes in ownership

* ffi/transient.rs (143 lines) moved from partial to complete. K owns
  lazy heap selection, image and memory state, dedicated allocation,
  bind, exact refusal text, rollback and drop order. The adapter holds
  the Context and the K loan, dispatches ash calls and counts handles.
* ffi/render_pass.rs (76 lines) moved from partial to complete. K owns
  attachment normalization, legacy, core or extension selection, injection,
  creation, result and transfer to the caller. Rust converts the ash
  pointer records and wraps the successful handle in the existing Owned.
* resources.rs now retains verified shader words, names, local sizes and
  module identities in K arenas. K selects the first stage and name match.
  legacy.rs sends the whole eviction decision to K in one call.
  ffi/resources.rs now routes set layout probing and creation through K.
  These three changes leave live integration work below.

## Evidence

Run `./check.sh` under examples/exact3/gpu/vulkan/objects with the
port environment. The compiler in the generated bindings is 3214567e49a7
(Update 7), which matches K_PIN. The heading of COMPILER.md says dc92ac9b.
The Rust pin is fa6a2bcc0b30, using rustc 1.100.1 on Linux x86_64.
The scratch builds leave the reference tree unchanged.

The pre-edit run on this compiler reproduced 928 vectors, 152 tests per
arm, 17 refused bypasses and 455 refusals in 459 mutation seeds. The
final run used 21 Rust fixture cases and 1,022 vectors. All 20 fixture
bypasses failed as intended. All 171 K tests passed on native O3,
ASan/UBSan, Pilot and wasm32. The 15 graphs include imported providers
and test drivers. Lean approved 645 of 1,052 sites, leaving 407 runtime
checks. These graph counts overlap.

The final run compared one million generated inputs each for byte, u32
and u64 hashing, render passes, transient images, lazy heap selection,
mip dimensions, feedback, eviction, layout creation and shader entry
lookup. All 11 million agreed. Entry lookup had 381,674 hits and 618,326
misses. Each of the 12 adapter paths rejected both skipping K and
discarding its answer, 24 negative controls in all. Recording devices
supplied the native replies. Slope vectors include signed zeros, infinities,
NaNs and subnormals compared by bits.

| Graph | Vectors | Tests | Lean approved / sites | Mutations refused / seeded |
|---|---:|---:|---:|---:|
| Original object helpers | 256 | 29 | 19 / 20 | 40 / 40 |
| Resource hash | 32 | 33 | 3 / 3 | 19 / 19 |
| Render pass dispatch | 30 | 6 | 12 / 20 | 40 / 40 |
| Memory requests | 28 | 6 | 136 / 164 | 40 / 40 |
| Cache histories | 6 | 6 | 39 / 94 | 38 / 40 |
| Table and retirement | 120 | 14 | 26 / 51 | 40 / 40 |
| Texture, view and sampler | 198 | 19 | 114 / 115 | 40 / 40 |
| Batch results | 70 | 9 | 39 / 62 | 40 / 40 |
| Attachment assembly | 72 | 7 | 29 / 139 | 38 / 40 |
| Bindings | 40 | 6 | 53 / 85 | 40 / 40 |
| Object creation | 28 | 6 | 71 / 91 | 40 / 40 |
| Graphics pipeline | 64 | 12 | 60 / 132 | 40 / 40 |
| Module retention and lookup | 36 | 5 | 26 / 52 | 40 / 40 |
| Cache eviction sequence | 40 | 10 | 10 / 16 | 36 / 36 |
| Refusal text | 2 | 3 | 8 / 8 | 31 / 31 |

The 562 refusals in 566 seeds include 40 archived refusals from
2f0700f0. Four equivalent changes remain in mutation-survivors.tsv.
The runner verifies fixed inputs and commands before reusing a sweep.
The changed memory guards, pipeline vectors and three new modules
received fresh sweeps. All 187 seeds in those five sweeps were refused.
The repository gate passed all seven budget categories, 22 cap tests,
issue format and 2,475 references across 337 LLP documents. The coverage
checker verified the seven paths and sizes against the Rust pin.

A resource-key baseline ran 500,000 batches of 32 words in each arm.
The first seven measured pairs gave median Rust and K times of 22.99
and 22.87 ms and 12 MiB peak process RSS for each. The repeat gave
40.33 and 45.34 ms and 10.5 MiB for each. The checksum matched throughout.
No integrated performance conclusion follows.

## Integration results and blockers

* Both the pinned and overlay Vulkan suites passed 166, ignored 11 and
  failed 1. Both exited 101. The failure in tests/astc_zero_init.rs:83
  was `expected TextureCompressionAstc refusal, got: create Vulkan instance: ERROR_LAYER_NOT_PRESENT; fix: provide a Vulkan 1.1 loader and any requested layer`.
  No driver manifest or requested validation layer was available.
  Only the transient heap choice test reached K in the suite. Moving
  eviction into K left a dead-code warning for the Rust BOUND constant.
* Both exact-gpu-census runs passed 34 and ignored 13. No object adapter
  call was observed from those tests. Rung 3 requires runtime coverage.
* The stock corpus build exited 101 at tests/support/bake_corpus.rs:37
  with `provide the pinned validator with EXACT_SPIRV_VAL`. The two
  test support files require that build. The six repair cases need real
  baked modules, independent view identities and cache readback. The nine
  lifetime cases need submission, completion, failure and teardown.
* resources.rs awaits a gpu/device reader for immutable frames and
  descriptor changes, with verified layouts and worker submission.
  legacy.rs needs encoder leases tied to queue completion. The Rust map
  still retains native holdings. ffi/resources.rs needs the device-bound
  gpu_allocator::vulkan::Allocator tokens for buffer and image requests.
  The five examples in repro/ passed native O3, ASan/UBSan and Pilot.
  Run python3 repro/check.py from this directory in the lane environment.
* The shared inventory assertion fails because ffi/resources.rs is absent
  from SEAMS.tsv. The combined build stops
  with `workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']`.
  Five admission sources are also unlisted. A separate scratch build
  restricted to the 59 declared sources from 15 manifests and 30 shared
  modules passed on native64 and wasm32, both 3,114 of 4,733 sites
  approved. This leaves the shared gate open. See NOTES.md for the lead.

## Next integration

Use the published opcodes with the native dispatcher and drive object
publication and retirement from the queue. Rerun the unmodified corpus
and dependent with the pinned validator, a Vulkan driver and validation
layers. Require observed K calls before promoting any row. Compiler
friction, including a reduced Lean cutpoint reproducer, is in the lane
root BLOCKERS.md.
