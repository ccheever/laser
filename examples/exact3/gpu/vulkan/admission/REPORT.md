# Vulkan admission lane

Work is partial. All six assigned rows are accounted for. The three
production files remain partial at rung 2. Two support files are replayed
at rung 2. The ASTC test remains untouched at rung 0.

| Rung | Files | Rust lines |
|---|---:|---:|
| 0 | 1 | 316 |
| 1 | 0 | 0 |
| 2 | 5 | 2,428 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 6 | 2,744 |

## What changed

All eight published modules are consumed by the admission owner.
None of the three source rows meets the complete standard yet.

* **preflight.rs, 653 lines.** K owns staged lookup tables, pass
  rebinding, shader key lookup and destination choice. Rust retains
  live object payloads, staged minimum tables, validation callbacks,
  integrated draw checks and some command diagnostics.
* **limits.rs, 426 lines.** K selects format queries, owns snapshots,
  streams SPIR-V, counts bindings across windows and merges sorted
  minimums. Rust supplies storage and native probes and converts the
  footprint to host usize. No 32-bit Rust runtime was tested.
* **pipelines.rs, 288 lines.** K checks image masks and render and
  compute entries, emits minimums, compares names and dispatch binding
  pages and writes public refusals. Rust still gathers the shader and
  descriptor views up front. Lookup error ordering and oversized
  nested non-name arrays remain open.

See AUDIT-RESPONSE.md for findings F1 through F4, including the eight
wrong answers reproduced before the fix. See NOTES.md for the requested
fields, span lifetimes and join changes.

## Checks

With Laser 3214567e, Exact3 fa6a2bcc and Rust 1.100.1 on Linux x86_64,
the release oracle passed 41 tests. Of these, 32 called K and nine
were Rust controls. The generated-name test ran separately with two
seeds. All 27 ABI entries rejected a bypass and a substituted Rust
answer. The live comparison rejected 19 altered K return values.

All 4,077 vectors and private guards passed 415 tests on each of native
O3, native ASan/UBSan, Pilot and Wasm32. Lean approved 727 of 1,323
native sites and 2,560 of 3,314 Wasm32 replay sites, leaving 596 and
754 residual checks. The K-only archive also built in an exported
checkout with no Rust tree and an empty compiler cache.
The release generators compared six million inputs across shader
capabilities, streaming scans, registry lookup, viewports and two
name seeds. All 11 arithmetic probes matched with overflow checks
enabled and debug assertions disabled, and vice versa.

All 17 reviewer edits compiled and were refused by fixed vectors.
Eight files contributed 597 fresh mutation results, including the
complete 317-fault draw sweep. Four files retained 152 results from
the same pin. Overall, 737 of 749 faults were refused. See
mutation-survivors.tsv for the 12 equivalent changes. A negative
test in scratch confirmed that a different failure name is rejected
even with equal failure counts. Both a changed measurement and an
edited evidence file were rejected without overwriting the file.

The lead's shared join stopped before compilation with this message.

    workers/join.txt omits ['workers/compiler.lsrk', 'workers/compiler_owner.lsrk', 'workers/handoff.lsrk', 'workers/warm_queue.lsrk']

The separate manifest run staged 45 declared sources from 15 groups
and 30 shared modules. After adding the standalone admission owner,
both combined libraries replayed all 4,077 admission vectors. Each
reported 2,939 of 4,390 Lean sites approved. No sibling files changed.

The early transfer-footprint baseline measured nine paired batches of
250,000 calls. Median elapsed time was 1.556 ms for Rust and 4.511 ms
for K. Combined child peak RSS was 11,520 KiB. See oracle/footprint.csv.
The new sorted-table run at 4,000 rows averaged 60 ns per Rust lookup
and 128 ns per K lookup across 100,000 calls. See oracle/growth.csv.
An earlier run exhausted shared disk during mutation and linking.
Removing old lane build outputs allowed both checks to finish. A
previous npm run performed an automatic update lookup outside the
lane allowance. It installed no package. This pass disables updates
and uses offline mode.

The offline repository gate passed 22 budget tests, issue formatting
and 2,475 reference checks in 337 LLP documents.

## Integrated failures

Both stock and overlay Vulkan suites passed 166, ignored 11 and failed
one at tests/astc_zero_init.rs:83. The overlay made 43 calls to seven K
entries. The mip test returned early without a device.

    expected TextureCompressionAstc refusal, got: create Vulkan instance: ERROR_LAYER_NOT_PRESENT; fix: provide a Vulkan 1.1 loader and any requested layer

Both exact-gpu-census suites passed 34 and ignored 13. No admission K
entry ran. Running the ignored game_frames_on_both_executors test
explicitly against the overlay failed at tools/gpu-census/tests/frames.rs:307
for each of the three scenes.

    no adapter; fix: install a GPU driver: No suitable graphics adapter found; noop support not compiled in, vulkan drivers/libraries could not be loaded, metal support not compiled in, dx12 support not compiled in, gl support not compiled in, webgpu support not compiled in

spirv-val from SPIRV-Tools 2025.1 is absent too. The four ASTC frame
literals ran against preflight only. GPU execution remains unverified.
These failures and the remaining ownership and range gaps preclude
rung 3. Matching stock and adapted results alone does not establish it.
