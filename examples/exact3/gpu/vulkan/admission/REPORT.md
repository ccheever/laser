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
* **limits.rs, 426 lines.** K selects format queries, owns typed
  snapshots, streams shader words and orders minimums. A binding table
  packed as pairs or triples can still exceed the u32 loan length.
  A 32-bit host conversion and very large descriptor counts are
  unverified. The shared format record omits the unused depth extent.
* **pipelines.rs, 288 lines.** K selects image masks and render and
  compute entries, emits minimums, checks dispatch and writes public
  refusal text. Rust gathers the view and shader spans up front. That
  still leaves error order on an invalid shared view and oversized
  nested inputs unresolved.

See NOTES.md for the requested fields, span lifetimes and join changes.
The lead's join script currently removes the new imports. The joined
test compiles its unchanged assembly and a second assembly containing
the standalone admission owner with the same published modules.

## Checks

On Linux x86_64 with Laser 3214567e, Exact3 fa6a2bcc and Rust 1.100.1,
the release oracle passed 34 tests. Twenty-five called K and nine
were Rust controls. The generated-name test ran separately. Skipping
any of the 24 ABI entries and substituting the original Rust answer
under challenge each produced the required failure. An independent
side-by-side adapter test rejected 16 altered return values.

All 3,482 vectors and private guards passed 347 tests on each of native
O3, native ASan/UBSan, Pilot and Wasm32. Lean approved 671 of 1,241
native sites and 2,115 of 2,816 Wasm32 replay sites, leaving 570 and
701 residual checks. The release generators passed one million cases
each for shader capability scans, streaming scans, registry lookup,
viewports and entry names.

Six edited files rejected all 232 seeds. Retaining the six unchanged
sweeps brings the total to 468 of 472 rejected. Four equivalent changes
are explained in mutation-survivors.tsv. The driver also checks the
three Rust render refusals in oracle/refusals. An earlier run exhausted
the shared disk during mutation and linking. Retrying after clearing
stale build outputs succeeded.

The offline repository gate passed 22 budget tests, issue format and
2,371 references in 337 LLP documents. An earlier run before this
follow-up triggered npm's automatic update lookup outside the lane's
network allowance. It installed no package. This follow-up disabled
updates and used offline mode.

The joined run passed 64 schema checks and 785 render, 1,224 runtime,
727 submit, 1,050 rules and 1,590 lifetime Wasm cases. Both combined
libraries replayed all 3,482 admission vectors. Each reported 1,965
of 2,802 Lean sites approved.

The transfer-footprint baseline measured nine paired batches of 250,000
calls. Median elapsed time was 1.556 ms for Rust and 4.511 ms for K.
Combined child peak RSS was 11,520 KiB. See oracle/footprint.csv.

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
