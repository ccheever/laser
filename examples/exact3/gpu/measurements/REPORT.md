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

## Independent audit response

The verdict was **VERIFIED WITH GAPS**. The reviewer agreed with Rust
on 114 edge records and caught seven of nine seeded K changes. The two
misses now fail focused tests at the exact launch tolerance and largest
finite parsed submission. The old infinity survivor is also refused.
[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) covers each finding, the missing
SDK path, cache key, mutation history and added substitution control.

The new K continuation keeps process and workload state between input
loans. Explicit evidence rows no longer accumulate in a single buffer.
A record scanner passes line boundaries across 64 KiB windows. K selects
the bytes needed for ranking and diagnostics and projects the results.

## Verification

- Clean archive of the port and base at `e94097cbf1`, macOS arm64,
  Rust 1.100.1. Both K libraries built without RUST_TREE. The five
  base files matched snapshot 007. Lean approved 1116 judge sites with
  592 residual and 735 fixture sites with 458 residual.
- All 522 files in the archive were unchanged after the build and check.
  Each of native O3, ASan/UBSan and Pilot passed 518 cases. Node ran
  250 Wasm cases. The 134 frame and 134 report replays used records
  regenerated from the pinned reference. The committed evidence.json
  matches the clean run.
- The six public record functions each matched stock on 1,000,018
  checked and 32,786 wrapping inputs. The checked runs included 93,609
  refusals per parser entry and 109,234 per report entry. Each mode
  also compared 134 full records across a split CRLF and 1000 float
  triples. Arithmetic NaNs compare by class. Other values compare by bits.
- The independent record and UTF-8 checks each ran one million cases.
  Both decoders agreed with Rust on a million frames, including 594,730
  refusals with matching errors.
- The ordinary check crossed 4 GiB using comments, accepted evidence
  rows and a launch decimal. The separate high-memory comparison in
  oracle/large.rs sent the same 4,294,967,323-byte launch and
  4,294,967,387-byte work record to Rust and K. Both matched.
- The fixed gate refused 57 K faults. Separately, the 196 current
  sampled mutations across 16 files have 174 refusals, two timeouts,
  15 subsequent regression cases and five documented equivalences.
  Each log row has a checksum. Unchanged input sets retain their pin.
- Stock and adapter each passed 15 module, 46 Vulkan admission,
  17 Metal admission, two bars, one no_translator and 12 Painter
  memory_and_seeds tests. The 93 passes overlap across targets.
  Four upstream bars tests remain ignored. All 28 Rust substitutions
  lost the required K dependency, as did the additional direct medians
  bypass. Discarding the findings list broke two original tests.
- The repository gate passed in 27.99 seconds, including all 22 caps
  tests and 2475 references with no errors or unchecked references.
- Nine alternating batches of 200,000 threshold calls had medians of
  377,458 ns Rust and 623,250 ns K. Each median peak RSS was 2096 KiB.
  Both counted 100,550 misses. Raw pairs are in oracle/bench.csv.

## Remaining limits and failures

The two partial rows are admission.rs (765 lines) and frame_bar.rs
(853 lines). A single irreducible field, exact original spelling on a
very long error, or combined reason and report outputs can still exceed
the u32 slice representation. Future work needs segmented input spans
and output publication. See BLOCKERS.md and repro/offset.lsrk.

Both stock and adapted bake_measurements exit 101 at the same Painter
assertion. The fixture says Texture and the bake says TextureUnfilterable.
This blocks matched_painter. Both matched_metal and matched_wgpu passed.
Linux x86-64 was unavailable. No rung 4 claim is made.
