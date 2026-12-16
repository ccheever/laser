# GPU measurements on Update 7

The local branch is lane/gpu-measurements. All changes in the Laser
checkout are under examples/exact3/gpu/measurements. Shipping Rust is
unchanged. The compiler pin is `3214567e49a7c269f30b969994aa3e2fde1541a2`.
The reference is `fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f`.

## Coverage

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 3 | 8 | 2580 |
| 2 | 3 | 268 |
| 1 or 0 | 0 | 0 |
| Total | 11 | 2848 |

Eight complete sources cover 496 lines. Two partial sources cover 1618
lines. The 734-line test module is replayed. The two registration modules
and quads.rs have real example callers, so they remain at rung 2.

The first Update 7 run passed 447 cases per arm. The
admission checkpoint passed 485. At that checkpoint the size review
identified three GPU inputs still restricted to a contiguous buffer.
The following rows returned to complete after their K implementations
passed the full differential check.

| File | Work now in K |
|---|---|
| frame_blocks.rs | Exact middle-rank selection across pages, CPU deltas and checked or wrapping serial and timing arithmetic |
| readback.rs | Accumulation across command pages, last-pixel selection and overflow-dependent read counts |
| quads.rs | Streaming checksum, schema traversal, UTF-8, lengths and read counting before a device submission |

K now assembles all six admission results and the three Vulkan reports,
judges ordered batches, formats the first error and preserves explicit
Evidence row boundaries. Rust lends input, converts results and raises
the returned panic message. The host performs Device and clock calls,
sleeps and yields. Opaque compiler and library fields move intact.

## Pre-audit rerun

1. The environment and installed compiler agreed on Update 7. Rust 1.100.1 ran the reference. The unchanged baseline passed 491 cases per arm.
2. A full Git archive of `5826aa872c` passed on macOS arm64 with fresh caches. All 68741 archived files were unchanged. Linux x86-64 was unavailable.
3. Both archives built with Lean before the oracle run, with RUST_TREE unset.
4. All 28 runtime substitution controls detected an unused K answer. The adapter matched all 93 stock test passes.
5. The eleven rows match the reference newline counts. The test file is replayed and no other port claims these paths.
6. The audit corrected device refusal order, returned the offending pixel count, checked retained byte lengths and compared decoder errors and panic text.
7. Six affected files were resampled. Nine unchanged executable files retained their pinned samples.

## Verification

- Both libraries built with RUST_TREE unset. Lean approved
  1066 judge sites with 575 residual, and
  735 fixture sites with 458 residual. The base comparison
  confirmed all five files match snapshot 007 by content.
- 495 cases per optimized, sanitizer and Pilot arm. Node ran 227
  Wasm cases. The two full record suites cover 134 harvested inputs.
- Each public record function matched stock Rust on 1000006 inputs
  with overflow checks and 32774 with wrapping and debug assertions.
  This includes 93602 checked parser refusals and 109227 checked
  reporting refusals. All 1000 exceptional and finite float triples
  matched. Arithmetic NaNs compare by class, other values by bits.
- The independent record and UTF-8 checks each ran a million cases.
  Both frame decoders matched the same million mutated frames, including
  594730 refusals with equal error text. The separate window probe processed
  4294967317 input bytes, 19 retained, 1 launch.
- The suite refused 34 fixed K faults and 28 of 28 independently built
  Rust substitutions. Dropping all findings failed 2 original tests.
  The latest samples for six affected files rejected 17 of 18
  mutations. The surviving manifest check validates the constructor’s own bytes.
  Across 15 files, 39 of the 45 retained samples were refused. Three
  misses have fixed regression tests and three changes are equivalent.
  The sample history is in research.md.
- Stock and adapter each passed 15 module, 46 Vulkan admission, 17 Metal
  admission, 2 Metal bars, 1 no_translator and 12 Painter memory_and_seeds
  tests. The 93 passes overlap across targets. Four Metal bars tests
  remain ignored upstream. Both live matched_metal and matched_wgpu ran.
  The unignored Metal loader calls first. The other frame_blocks entries
  run in the instrumented host with explicit clock and overflow cases.
- Nine paired 200000-call batches had medians of 377542 ns Rust and
  571583 ns K. Peak RSS medians were 2096 KiB each. The timing varied
  substantially under load. Raw pairs are in oracle/bench.csv.

## Remaining limits and failures

The retained record and diagnostic buffers of admission.rs (765 lines)
and frame_bar.rs (853 lines) still need u32 offsets. The adapter
checks each append before writing the prefix or retained bytes. A long ignored
comment can cross 4 GiB. A retained field that large cannot be indexed
in the current representation. See BLOCKERS.md and repro/offset.lsrk.
No coverage increase is claimed for either file.

Stock and adapted bake_measurements exit 101 at the same Painter
assertion. The fixture says Texture and the bake says TextureUnfilterable.
The check preserves this failure and compares it independently.

The final repository `npm run check` passed in 33.67 seconds, including
22 caps tests and 2371 references. Earlier timeouts are in BLOCKERS.md.
The lane check passed and wrote evidence.json in scratch. The checked-in
copy matches that result. No independent review or rung 4 claim is included.
