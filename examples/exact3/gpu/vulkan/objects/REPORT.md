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

No row advanced in this pass. All 13 named shared modules are imported
by the K files for their assigned rows. State tests cover the published
interfaces. The live overlay exercises a subset of those interfaces.

* resources.rs (1,204 lines, partial) now routes the live and staged key
  map and the four pipeline minimum maps through K. K selects native
  positions, publishes sorted minimum spans, indexes reflection through
  generation directories and coordinates completion turns. Typed helpers
  retain device faults, binding checks, format replies and view leases.
  The scratch preflight readers borrow ordered rows. Their own staged
  preflight maps remain in Rust.
* legacy.rs (377 lines, partial) now uses K for pass and framebuffer
  lookup, pending publication, serial updates, retirement and eviction.
  The Rust overlay retains the native owners at the returned positions.
  K tests exercise the encoder pool lease through completion.
* ffi/transient.rs (143 lines, complete at rung 2) now keeps the injection
  point, native result, loss observation, idle snapshot and exact refusal
  in K through rollback. The caller retains the actual Rc and issues ash
  calls. The existing ffi/render_pass.rs row remains complete at rung 2.

## Evidence

Run `./check.sh` under examples/exact3/gpu/vulkan/objects with the
port environment. The compiler in the generated bindings is 3214567e49a7
(Update 7), which matches K_PIN. The heading of COMPILER.md says dc92ac9b.
The Rust pin is fa6a2bcc0b30, using rustc 1.100.1 on Linux x86_64.
The scratch builds leave the reference tree unchanged.

The group check ran 25 Rust fixture cases and 1,273 vectors. All
24 differential bypasses failed as intended. All 213 tests passed
on each of native O3, ASan/UBSan, Pilot and wasm32. The 19 graphs
include overlapping imports and test drivers. Lean approved 898 of
1,495 sites and left 597 runtime checks. The resource key graph was
added during the full run and checked with the same unit runner. The
manifest check required every production file in order.

The final run compared 14,000,000 generated inputs. A million per path
covered bytes, u32 and u64 hashing, the live map, cache histories, minimums,
render passes, transient images, lazy heap selection, mip dimensions,
feedback, eviction, layout creation and shader entry lookup. Lookup had
381,674 hits and 618,326 misses. The 24 adapter paths each rejected
skipping K and discarding its result, 48 controls in all. Native effects
were recorded. Graphics slope comparisons use bits, including both zeros,
infinities, NaNs and subnormals.

| Graph | Vectors | Tests | Lean approved / sites | Mutations refused / seeded |
|---|---:|---:|---:|---:|
| Original object helpers | 256 | 29 | 19 / 20 | 40 / 40 |
| Resource hash | 32 | 33 | 3 / 3 | 19 / 19 |
| Render pass dispatch | 30 | 6 | 12 / 20 | 40 / 40 |
| Memory requests | 28 | 9 | 173 / 219 | 40 / 40 |
| Cache histories | 6 | 6 | 39 / 94 | 38 / 40 |
| Table and retirement | 120 | 14 | 26 / 51 | 40 / 40 |
| Texture, view and sampler | 198 | 19 | 114 / 115 | 40 / 40 |
| Batch results | 70 | 11 | 50 / 76 | 40 / 40 |
| Attachment assembly | 72 | 7 | 29 / 139 | 38 / 40 |
| Bindings | 40 | 6 | 53 / 85 | 40 / 40 |
| Object creation | 28 | 6 | 71 / 91 | 40 / 40 |
| Graphics pipeline | 64 | 12 | 60 / 132 | 40 / 40 |
| Module retention and lookup | 36 | 6 | 31 / 60 | 40 / 40 |
| Cache eviction sequence | 40 | 10 | 10 / 16 | 36 / 36 |
| Refusal text | 2 | 3 | 8 / 8 | 31 / 31 |
| Pipeline minimum spans | 67 | 9 | 20 / 50 | 40 / 40 |
| Device outcomes and holdings | 72 | 11 | 27 / 67 | 40 / 40 |
| Live pass cache | 48 | 9 | 119 / 200 | 40 / 40 |
| Resource key map | 64 | 7 | 34 / 49 | 40 / 40 |

The 722 refusals in 726 seeds include 40 archived refusals from
2f0700f0. Four equivalent changes remain in mutation-survivors.tsv.
All 280 seeds were rejected across the seven changed K files. The
remaining sweeps retained their original pins and input hashes.
The repository gate passed all seven budget categories, 22 cap tests,
issue format and 2,549 references across 337 LLP documents. The coverage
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
  Only the transient heap choice test reached K in the suite. Rust
  warned about unused BOUND and test-only object accessors.
* Both exact-gpu-census runs passed 34 and ignored 13. No object adapter
  call was observed from those tests. Rung 3 requires runtime coverage.
* The stock corpus build exited 101 at tests/support/bake_corpus.rs:37
  with `provide the pinned validator with EXACT_SPIRV_VAL`. The two
  test support files require that build. The six repair cases need real
  baked modules, independent view identities and cache readback. The nine
  lifetime cases need submission, completion, failure and teardown.
* resources.rs needs a finished-frame reader, descriptor changes and
  verified shader inputs from the frame and worker owners. Rust still
  owns live payload construction and submission. legacy.rs still builds
  the pass key and begin record in Rust and needs the actual encoder
  lease and accepted serial. ffi/resources.rs needs the device-bound
  gpu_allocator::vulkan::Allocator tokens. All five boundary probes
  passed on native O3, ASan/UBSan and Pilot via python3 repro/check.py.
* The shared inventory assertion fails on 11 unlisted partial paths.
  The objects path is ffi/resources.rs. The default combined build stops
  with `workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']`.
  Further stops were `FileNotFoundError: access/owner/order.txt` and
  `unknown import surface_entry.lsrk in windows/live.lsrk`. A separate
  scratch build resolved those paths and verified 108 sources from
  15 groups and 32 shared modules on native64 and wasm32. Both approved
  5,185 of 7,973 sites. The default gate remains open. See NOTES.md.

## Next integration

Use the published opcodes with the native dispatcher and drive object
publication and retirement from the queue. Rerun the unmodified corpus
and dependent with the pinned validator, a Vulkan driver and validation
layers. Require observed K calls before promoting any row. Compiler
friction, including a reduced Lean cutpoint reproducer, is in the lane
root BLOCKERS.md.
