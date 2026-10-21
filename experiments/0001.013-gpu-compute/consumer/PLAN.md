# Exact SVG filter queue experiment — 2026-10-21

[confirmed] ccheever, 2026-10-21: requested the next useful experiments after
the initial GPU results were integrated into Laser's design. Existing Studio
machine authorization continues to apply.

## Consumer and question

[observed] Exact commit `814f12e7250af76f86d828c44b5c208cdd4ba292` already has
a Metal SVG filter encoder, a Core Image alternative, and a Rust CPU rasterizer.
`SvgFilterLive.kick` permits two outstanding GPU pictures and coalesces pending
updates. Its resident path renders a scene to a texture, filters into IOSurface,
and hands that surface to Core Animation. This experiment extracts the **filter
slice**, using the unmodified production encoder and shader. It does not run
the complete application, its scene traversal, or display scanout.

[inferred] Ask whether additional in-flight work helps that slice, which input
boundary changes the answer, and whether bounded latest-update scheduling can
keep latency and retention under control. This displaces another synthetic
kernel benchmark; it does not allocate a Laser backend or modify Exact.

## Workload and controls

- Pin and export the actual source from the commit above into ignored build
  storage; record every source hash. Compile `SvgFilterMetal.swift`,
  `SvgFilterGPU.swift`, and `SvgFilter.metal` without edits. Compile the two
  dependency-free Rust crates at `-O`, for `apple-m1` (usable on both machines).
- Use the existing `SvgFilterMetalTests.testTheCSSChainMatchesCoreImage`
  four-operation chain: blur 2, drop shadow (sigma 6, dy 10, black alpha .45),
  saturation 1.8, hue matrix. Use its three-shape image, with deterministic
  changes of position/color between frames. Sizes: 240×180, 800×600, 1600×1200.
- Primary boundary: prepared CPU RGBA pixels → completed BGRA IOSurface.
  Include GPU source upload, CPU input copy/output conversion, encoding,
  submission and completion. Source drawing, allocation of reusable pools,
  pipeline compilation, and final display are outside warm timing.
- Resident GPU input is a separately labelled boundary: preloaded texture →
  completed IOSurface. It is relevant to the consumer's live path, but excludes
  CARenderer producer cost and cannot earn a CPU-to-GPU speedup claim.
- GPU queue depths 1, 2, 4, 8. The original encoder's work textures remain
  shared on its single ordered queue; output/input slots stay reserved until
  acknowledged completion. CPU controls run the actual optimized Rust code,
  with one and multiple independent frames concurrently. CPU concurrency is
  capped at eight to bound temporary image storage; this is an incumbent
  control, not a claim to be the best possible multicore filter implementation.
  Probe Core Image's software renderer as another CPU control if supported.

## Correctness before measurement

- Compare serial Metal output with the existing Core Image oracle using the
  incumbent test's **mean absolute channel error < 1.5/255**. Report maximum
  error and differing channel count as well; no threshold tuning after seeing
  results. This is a rendering relation, not strict Laser arithmetic equality.
- Compare queued Metal outputs **byte for byte** with serial Metal for each
  input at every tested depth. Include odd dimensions and changing frame IDs.
  Compare CPU controls to the same Core Image oracle; a failed relation makes
  that route ineligible for an equivalent-result speedup claim.
- Negative controls: wrong frame identity and wrong color coefficients must
  be detected. A deliberately incorrect ownership state is tested without
  freeing storage that a real GPU can still access.
- Hold actual submissions behind an `MTLSharedEvent`, close/cancel the logical
  owner, reject new work and incompatible slot reuse, then signal and drain.
  Late output must not publish to the closed generation. Test cancellation
  separately from physical retirement and from completion of accepted work.
- This harness tests its scheduler/adapter, not the unmodified application's
  lifecycle machinery or a nonexistent Laser checker.
- Separately hold a downstream GPU reader after its producer has completed.
  Completion of the producing command buffer must not authorize reuse while
  that reader still owns the surface. A real gated blit checks the preserved
  bytes before the consumer lease is released.

## Measurements

- First perform a short preflight, then two independently ordered final runs
  on Studio B and the local M5 where available. Preserve failures and pilot
  evidence. Warm each condition before a measured interval, then run for at
  least 3 seconds, capped at 100,000 accepted frames to bound record storage.
- Include continuous 20-second resident runs at depths two and four, beyond
  the short matrix. These still do not establish thermal equilibrium.
- Record every accepted frame's arrival/admission, submission, completion and
  GPU duration where available. Report completed throughput; admission-to-ready
  and arrival-to-ready p50/p95/p99; process CPU time; completed, superseded and
  rejected counts; peak pending/in-flight work; known pool bytes and process
  high-water RSS. Pool accounting is not a bound on framework allocation.
- Closed-loop measurements block the producer at the configured depth. An
  open-loop 120 Hz case and an overload case keep only one latest pending
  update. Account for offered = accepted + superseded (after final drain),
  and distinguish dropped updates from successfully completed frames. Latency
  begins at the scheduled arrival, including host scheduling lateness.
- Exercise a separate GPU queue doing bounded offscreen render passes as
  contention. This is controlled synthetic rendering load, not a measured
  product trace. Report its submitted/completed work alongside filter work.
- Primary GPU choices and CPU controls use the same observation boundary.
  All final paths must pass preflight; final output is checked again after each
  measured condition. Performance runs do not read back every resident frame.
- A queue depth is useful only with its measured latency and memory cost.
  Retain negative outcomes. No universal threshold, energy claim, presentation
  deadline guarantee, or Laser performance result follows from this experiment.

## Reproduction sources

[observed] Source paths relative to Exact: `host/apple/Sources/ExactKit/`
(`SvgFilterMetal.swift`, `SvgFilterGPU.swift`, `SvgFilterLive.swift`),
`host/apple/metal/SvgFilter.metal`,
`host/apple/tests/ExactKitTests/SvgFilterMetalTests.swift`, `svg-filter/src/`,
and `host/svg-raster/src/`. `prepare.py` records the exact exported files and
build commands. The experiment lives under
[LLP 0001.013](../../../llp/0001.013-gpu-parallel-computation.rfc.md#6-open-questions).

[observed] Metal GPU timestamps are read after completion, following Apple's
[completion-handler documentation](https://developer.apple.com/documentation/metal/mtlcommandbuffer/addcompletedhandler%28_%3A%29).
Completion-to-display remains outside this slice's measured boundary.
