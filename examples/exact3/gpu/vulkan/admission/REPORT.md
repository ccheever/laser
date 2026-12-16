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

K owns the numeric and reflection checks, command-prefix state, draw
cache, format table operations and limit and texture refusal text.
The remaining work needs the lead's live queue, shader, view and object
connections, an updated aggregate import list, and a Vulkan host with
a suitable driver, validation layer and shader validator. See NOTES.md
and research.md in the admission group.

## Checks

On Linux x86_64 with Laser 3214567e, Exact3 fa6a2bcc and Rust 1.100.1,
the release oracle ran 26 tests. Seventeen called K and nine were Rust
controls. All 14 per-entry bypasses caused the required differential
failure. The 1,573 vectors and private guards passed 161 tests each
on native O3, native ASan/UBSan, Pilot and Wasm32. Lean approved 413 of
827 native sites and 1,144 of 1,629 Wasm32 replay sites, leaving 414
and 485 residual checks respectively.

The mutation sweep seeded 280 changes across seven files and rejected
276, with zero timeouts. The four equivalent survivors change a minimum
or maximum at equality or the uppercase flag for decimal output. See
mutation-survivors.tsv. The repository gate passed 22 budget tests,
issue format and 2,305 reference checks across 337 LLP documents.
Its first run triggered npm's automatic update lookup, an unintended
GET to the npm registry outside the lane's network allowance. No package
was installed. The repeat gate passed offline with updates disabled.

The separate `./check.sh joined` run passed 64 schema checks, the lead's
785 Wasm result cases and all 1,573 admission vectors against each
combined native and Wasm32 library. Both aggregate builds reported
1,526 of 2,134 Lean sites approved.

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
The runtime adapter still relies on Rust to resolve validated metadata,
traverse commands and convert the K minimums to the BTreeMap required by
resources.rs. The current join drops the shared pass and format imports.
These gaps preclude rung 3 even with identical test outcomes.
