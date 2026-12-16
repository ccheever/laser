# OS text sessions

The first slice compared EXOG length admission with the painter bitmap returned by Rust. Prefixes and a trailing byte catch a relaxed length check. The expanded replay also covers pixel copying and shaped lines.

## Whole session

The expanded replay compares the raw fields and encoder output, every ASCII code and premultiplied pixel, shaped glyph spans, run breaks and flags, retry outcomes and cache traces. The 512-entry eviction test starts at a private full state. The original overlap test checks nested calls through the shim. The K retry protocol carries capacity and retry state, including zero and oversize responses. The initial Rust shim kept a retry flag. The revised browser loop resumes got_web with a lock result and import lengths. K tracks private ownership, capacity, phase and attempt count. The engine holds a tagged binding and returns slots for the host to release and install. The private Apple route is exercised with a platform tag only. The synchronous bridge has no cancellation method. Base snapshot 007 supplies base_scalar and base_validate unchanged. Painter records cross as packed words and text as UTF-8. The bridge uses the Rust painter and host API for the types that carry these values.

The host owns mutex acquisition, overlapping scratch loans, OS handles, native imports and returned Rust values. K retains no pointer into those. On a miss it charges once, returns a backend request, validates the completed packet and reserves a span. An insufficient byte store returns the required capacity before the entry becomes visible. Caching the complete packet adds decoding on hits. Retaining high-water storage after eviction trades memory for fewer allocations. Scripted platform replies exercise the Apple logic. Real font shaping, drawing and Metal submission remain untested on Linux.

Chronobounce could not obtain a wgpu device. Its failure at render_end_to_end.rs line 184 occurs before it constructs a glyph engine. The checker preserves the failure text and requires matching test names and counts. No claim above rung 2.


## Added cases and limits

The packet size probe compares the Rust decoder at 4,095, 4,096 and 4,097 zero glyphs. K replays the length decision on those counts and extents. The regular packets cover full field validation. Five banner runs cover the two fallback lines from os_glyphs.rs, an empty line, a final letter, and a document whose first line is empty. The harness compares all source spans, separators and origin heights with ordinary, NaN, negative and zero line gaps. A truncated EXSL reply must fall back. The malformed-bridge vector uses the stock fallback output for the text. A mutant trusting the reply traps in all three arms. Private state tests cover capacity retry without publication, the counter ceiling, cache reset and scratch contention. The unmodified nested bridge test runs against the adapter.

The fixed 5 by 7 glyph bytes are committed as K data. The build never reads Rust to construct the font or shader inputs. The host supplies storage for decoded Rust records and names. The header, spans and ten-word glyph rows are K data. Rust owns platform handles, dynamic bridge calls and Mutex acquisition. See the scripted Apple input replay below for the two conditional tests. Both the benchmark and the tests include host storage allocation. The K raster benchmark lends 1,024 zeroed bytes even when a smaller bitmap is returned, which costs extra for letters.

## Additional platform probes

I used the checker overlay with the adapter and compiled K archive to check the browser-specific Rust declarations and try another dependent. The first Wasm check caught a u16 glyph ID widened to u32 in the browser import call. Passing the original u16 fixed E0308. The Wasm Cargo check and the four native tests passed on rerun. It checks types only. Running the K suite under Node is separate. The contract-web package has no tests and cannot supply integrated evidence. Vector Swarm ran six tests, including three successes. Two calls could not acquire a wgpu device, and Vulkan baking could not find spirv-val. The failure output is in [oracle/platforms.txt](oracle/platforms.txt). To repeat using the checker overlay, set OUT to the first path printed by check.sh in the same environment.

```bash
export PORT_DIR="$OUT" PORT_ABI="$OUT/abi/port.rs"
export PKG_CONFIG_PATH="$(dirname "$OUT")/alsa:${PKG_CONFIG_PATH:-}"
cd "$OUT/copy/game"
cargo check --offline --locked --target wasm32-unknown-unknown -p exact-game-os-text
cargo test --offline --locked --no-fail-fast -p exact-game-os-text --lib --test os_glyphs
cargo test --offline --locked --no-fail-fast -p exact-game-vector-swarm
```

## Additional mutation probes

Zero glyphs is a valid EXSL boundary. The bitmap vectors include an invalid format with matching total length and dimensions immediately beyond the cap. K checks exact and short output loans for packets, glyphs and the memo store. A 32-pixel lightning badge exercises the 28-pixel advance cap. The browser replay now distinguishes an empty discard from publication and follows the original lock decision through both attempts.

## Baseline

The workload is 20,000 alternating letter and badge rasterizations, summing all output pixel bytes. Six release pairs with alternating execution order in [oracle/bench.csv](oracle/bench.csv) have equal checksums. The timer covers the workload. Peak RSS covers the whole process including host initialization. Cargo release and optimized rustc are compared with Clang -O3 and contraction disabled. Shared-machine timings are descriptive.

| Engine | Median ms | Range ms | Peak RSS range KiB |
|---|---:|---:|---:|
| Rust | 26.30 | 16.06–28.94 | 10752–11520 |
| K | 33.10 | 32.84–36.55 | 9984–11520 |

## Recorded checks

[Evidence](evidence.json) records 328 Rust comparisons in 9 groups. Optimized native, forced sanitizer checks and Pilot agreed. Node passed all 9 WebAssembly groups. The suite rejected 59 source mutations. Lean approved 283 sites with 277 residual sites on each target, including the joined providers. Residual sites retain runtime checks. All four native tests passed. Stock and overlay Chronobounce both passed five tests and failed one. The separate Vector Swarm probe is excluded from rung counts.

## Generated comparisons

The seeded run compared 13,003,000 results across 13 operations. Inputs are shared across related operations. [The packet and layout generator](oracle/generated.rs) and [the Apple generator](oracle/apple_probe.rs) define the input grammars and seeds. [The run log](evidence.json) lists per-operation totals, the entries reached by the original integration suites and the test binary used to reject each of 18 skipped integration calls. The Apple harness separately requires seven more K returns and rejects a skip of each.

## Scripted Apple inputs

The test input replay includes the first CoreText test body verbatim. It also takes the second test’s texture handles, banner, paint list and call to Replay::new_with_rasterizer. That constructor consumes the rasterizer synchronously. Both stock and port build the replay and make the same calls, including draws. The probe requires completed K shaping and rasterization in each case and reruns each with both operations individually disabled. It omits shader compilation, device submission and readback. The platform-gated tests in the ordinary Cargo run are unchanged. Replaying all os-text inputs here establishes rung 2 only.

## Apple differential results

The first native run differed on input 1,056 with width -0.0. Rust's nonnegative width was +0.0. Selecting the second maximum operand on a tie corrected both width and advance. The stock recording checks both, and checks a -0.0 glyph Y after inversion. Rust and K then matched 1,001,000 shape, face and raster comparisons apiece. The generator includes signed zero, subnormal inputs, NaNs, both infinities and wide indices. It compares all finite results by bits and NaNs by class. A full table still reuses existing names and maps an unknown name to slot zero. Checked padding overflow is a panic on both sides.

The [Apple sample](oracle/kmutate-apple.tsv) on compiler 3214567e refused 38 of 40 changes. The two equivalent changes are explained in [the survivor table](mutation-survivors.tsv). The earlier samples in oracle/kmutate-final.tsv cover unchanged modules.


## Adapter result controls

The unmodified tests and generated comparisons run first. An additional scratch binary builds the original Rust body and the adapter together. For each binding, [the control](oracle/answers.py) observes the successful call, changes one scalar or output buffer and requires a different public result or a failed reference assertion. A second run catches the changed operation and returns the original Rust scenario result. The control must reject this fallback even though the completed K call was observed. Each process selects exactly one binding from the same instrumented build.

This proves dependence on the selected output for the exercised inputs. It does not show that every individual output field is consumed. The original workspace checks integer overflow in both development and release. The standalone Rust comparisons also enable overflow checks. Timing results omit the trace and fault hooks.
