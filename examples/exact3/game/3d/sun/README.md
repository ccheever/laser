# Directional shadows

The sun group owns the two source files and five test files listed in
its coverage.csv. The contract below uses the root frozen G3Shadows and
the game-math provider. The producer owns cached G3Fit rows, their view
lifetimes and registration. A sun operation borrows inputs and computes
new outputs without retaining them. The caller publishes successful
results and discards failed scratch.

| Rust item | K counterpart and contract |
|---|---|
| SHADOW_PASSES and NAMES | g3_sun_pass writes one of the three depth pass names |
| shadow_receiver_wgsl | g3_shadow_receiver_wgsl validates the count and emits the receiver into a caller loan |
| Parts, PARTS, PARTS_HIGH, declare_rigid and read_cascades | g3_sun_plan emits ordered depth, sampler, colour, depth-bias and binding commands for both producer modes |
| text_common, text_standard and text_high | g3_sun_text assembles the bindings, cases and selected shader text |
| fit, fit_with_room and splits | g3_cascade_fit and g3_splits take G3Shadows, a camera loan and flags and return three column-major matrices and four boundaries |
| DEFAULT_HIGH_FILTER_RADIUS, MIN_FILTER_RADIUS, MAX_FILTER_RADIUS and HIGH_CASCADE_BLEND_FRAC | g3_sun_constant indices 0..3, raw binary32 |
| ShadowQualityFault, apply_high_shadow_fault | G3ShadowQualityFault and g3_sun_fault implement the three development edits with missing-anchor refusal |
| cascade_room and check_cascade_room_invariant | g3_cascade_room and g3_cascade_slack return the guard and the worst normalized margin |
| SHADOW_HIGH_CORE_WGSL | g3_sun_core publishes the K-kept high quality WGSL source |

The camera loan is 16 u32 words. Word 0 is 1 for perspective, 2 for
orthographic and 0 for unsupported. The other words carry binary32 bits,
in order, for vertical angle or height, near, shift x and y, aspect,
translation xyz, quaternion xyzw and direction toward the sun xyz.
Fit flags use bits 0, 1 and 2 to enable snap, reach and room. The fit
writes 48 raw matrix words in cascade order. Splits writes four raw
depths. Use the high or standard guard unless supplying a room override.
The original renderer holds all OS and GPU handles. The standalone
CPU fit follows the original array iterators even for unvalidated
settings. It computes up to four split boundaries with the supplied
divisor and writes at most three matrices. The registration plan and
receiver text refuse a fourth pass.

## Checks and evidence

From the crate directory run `./sun/check.sh` to reharvest stock
answers in scratch, compare them with committed rows, verify both
targets with Lean, run the three native arms and Wasm, and reject
seeded edits. The subgroup evidence covers rungs 1 and 2. Run the
root `./check.sh` for rung 3. The parent [evidence](../evidence.json)
records the joined library, the unchanged packages, the live fit
comparison and the K functions reached by each shadow test.
`./sun/check.sh replay` reruns the committed Wasm comparisons.
`./sun/check.sh bench` prints raw timing and memory observations.

The five production K files contain 348 lines. The group oracle has
615 Rust, 138 Python and 114 K lines. The adapter adds 311 Rust lines.
The seven-line group shell driver uses the shared harness. These
scaffolding counts are included in the lead's totals.
