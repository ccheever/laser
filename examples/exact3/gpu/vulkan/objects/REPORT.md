# Vulkan objects report

The group remains at differential coverage. The seven assigned rows
total 2,717 Rust lines. These are whole-file sizes. No source file has
a complete replacement, and neither support file has a full replay.

| Highest rung | Rust files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 2 | 581 | Untouched test support |
| 1 | 0 | 0 | |
| 2 | 5 | 2,136 | Partial source |
| 3 | 0 | 0 | Blocked |
| 4 | 0 | 0 | Coordinator only |

## Evidence

Run `./check.sh` under examples/exact3/gpu/vulkan/objects with the
port environment. The compiler in the generated bindings is 3214567e49a7
(Update 7), which matches K_PIN. The heading of COMPILER.md says dc92ac9b.
The Rust pin is fa6a2bcc0b30, using rustc 1.100.1 on Linux x86_64.
The scratch builds leave the reference tree unchanged.

The 18 Rust fixture cases produced 928 vectors. All 17 tested bypasses
failed the comparison as intended. All 152 K tests passed on native O3,
ASan/UBSan, Pilot and wasm32. The 12 graphs include imported providers
and test drivers. Across these builds Lean approved 601 of 976 sites,
with 375 checks left at runtime. These are overlapping graph counts.

| Graph | Vectors | Tests | Lean approved / sites | Mutations refused / seeded |
|---|---:|---:|---:|---:|
| Original object helpers | 256 | 29 | 19 / 20 | 40 / 40 |
| Resource hash | 32 | 33 | 3 / 3 | 19 / 19 |
| Render pass dispatch | 30 | 6 | 12 / 20 | 40 / 40 |
| Memory requests | 28 | 5 | 136 / 164 | 40 / 40 |
| Cache histories | 6 | 6 | 39 / 94 | 38 / 40 |
| Table and retirement | 120 | 14 | 26 / 51 | 40 / 40 |
| Texture, view and sampler | 198 | 19 | 114 / 115 | 40 / 40 |
| Batch results | 70 | 9 | 39 / 62 | 40 / 40 |
| Attachment assembly | 72 | 7 | 29 / 139 | 38 / 40 |
| Bindings | 40 | 6 | 53 / 85 | 40 / 40 |
| Object creation | 28 | 6 | 71 / 91 | 40 / 40 |
| Graphics pipeline | 48 | 12 | 60 / 132 | 40 / 40 |

The 455 refusals in 459 seeds include 40 archived refusals from
2f0700f0. Four equivalent changes remain in mutation-survivors.tsv.
The runner verifies fixed inputs and commands before reusing a sweep.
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
  The transient heap choice test reached K. The five forwarding fragments
  do not replace the rest of the crate.
* Both exact-gpu-census runs passed 34 and ignored 13. No object adapter
  call was observed from those tests. Rung 3 requires runtime coverage.
* The stock corpus build exited 101 at tests/support/bake_corpus.rs:37
  with `provide the pinned validator with EXACT_SPIRV_VAL`. The two
  test support files require that build. The six repair cases need real
  baked modules, independent view identities and cache readback. The nine
  lifetime cases need submission, completion, failure and teardown.
* resources.rs needs a finished command reader, resource changes,
  retained shader words, reflection, minimums and live worker and queue
  integration. legacy.rs needs encoder and submission serials tied to live
  passes. The three ffi files need native dispatch and device retention,
  including the real allocator for buffers and images. Rust fixtures
  record those effects. They do not execute device operations.
* The shared inventory assertion fails because ffi/resources.rs and
  ffi/render_pass.rs are absent from SEAMS.tsv. The combined build stops
  with `workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']`.
  Five admission sources are also unlisted. A separate scratch build
  restricted to the 56 declared sources from 15 manifests and 30 shared
  modules passed on native64 and wasm32, both 3,093 of 4,693 sites
  approved. This leaves the shared gate open. See NOTES.md for the lead.

## Next integration

Use the published opcodes with the native dispatcher and drive object
publication and retirement from the queue. Rerun the unmodified corpus
and dependent with the pinned validator, a Vulkan driver and validation
layers. Require observed K calls before promoting any row. Compiler
friction, including a reduced Lean cutpoint reproducer, is in the lane
root BLOCKERS.md.
