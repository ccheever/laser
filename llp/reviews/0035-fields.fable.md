# LLP 0035 line field passing — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable (claude-fable-5-2), high effort, subscription and no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the line field alternatives, RFC excerpts, implementation candidates and comparison results. Dispositions are in LLP 0035.002.
**Input:** Laser-Fields.tggtZ8/panel/fields.txt, SHA-256 b901a738fcca4804d954882b3efe4e2d0d71a8f1af4ecbbe3973a3a327e2e25d

## Findings

**1. The narrow path does not target the parity residual.**
- In this archive K trails optimized Rust on every workload, which the section omits: short +10.40 [7.64, 12.43], rich +4.44 [2.72, 6.35], replay +2.85 [1.02, 4.96], long +1.78 [0.13, 3.88].
- The short gap is about 29 ns per line; long's is about 0.7 ns per glyph. The cost sits at the per-line boundary, not in glyph arithmetic.
- The shortcut removes roughly 8 of 33 chained multiplies per glyph in both arms. The absolute gap stays and the percentage gap widens; it only helps against shipping Rust.

**2. "Keep the existing ABI" is shown for arguments only.**
- Every arm kept the status return with the result written to memory.
- [inferred] That puts `h` through a store and reload on the serial multiply chain at every call, while arguments are off it. This would explain the uniform nulls.
- All exports certify `no_trap`, so a register return (value, or status plus value) keeps the check. That arm is untested.

**3. The shortcut strands the middle path and the workloads flatter it.**
- Replay, short and long become 100% narrow and rich 0%, so no primary workload runs the zero-offset 32-bit path.
- Fixture offsets are cumulative, so [inferred] text beyond 64 KiB runs only that path; recorded ends of at most 24 are not representative.
- The mixed control should be primary: crossing 65,536 mid-line, alternating per glyph, with rich guarded (only −3.43% against shipping).
- Repeat noise is about ±2%, so parity on long and replay needs a pre-declared margin and more pairs.

**Correctness:** I found no defect by hand. ZERO2 and ZERO4 equal PRIME², PRIME⁴; narrow byte counts match the fallback; Rust's `P³` fold and unparenthesized `|`/`==` are equivalent. ZERO8 I checked only in its low 16 bits, so assert the literals against PRIME.

## Recommendation

Do not stop, and do not adopt.

1. Keep named records and the argument ABI.
2. Run the return-path arm and the Rust-producer comparison at the record boundary on short first.
3. Then test the narrow path as a shared algorithm change in both languages, judged on the mixed control.

The cost is a third hand-unrolled glyph path in each language.
