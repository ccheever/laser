# LLP 0035 line field passing — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the line field alternatives, RFC excerpts, implementation candidates and comparison results. Dispositions are in LLP 0035.002.
**Input:** Laser-Fields.tggtZ8/panel/fields.txt, SHA-256 b901a738fcca4804d954882b3efe4e2d0d71a8f1af4ecbbe3973a3a327e2e25d

### Findings

1. **The narrow glyph path targets the wrong bottleneck and cannot close Rust parity.**
   `long` (4,097 glyphs, 1 line) trails optimized Rust by only +1.8–2.5%, whereas `short` (4,096 glyphs, 512 lines) trails by +10.4–11.3% and `rich` by +4.4–4.5%. The gap lives in per-line metadata (`line_head`/`line_tail`) and boundary overhead, not glyph hashing. Adding the same 16-bit shortcut to both K and optimized Rust cannot close parity—shrinking glyph work will likely *widen* the relative `short` gap while adding branch and code-size overhead to `rich` and any real document exceeding 64 KiB (`start`/`end > 65,535`). The shortcut overfits the tiny replay and synthetic ranges (`end <= 24` and `4,096`).

2. **The Rust comparison is confounded, and the ABI test left the main boundary cost unmeasured.**
   Optimized Rust uses `#[inline]` functions whose `Result<u64, ()>` is trivially elided, while K pays `@export_abi` status checks, output pointers, and un-inlined metadata crossings. Keeping typed records is supported by the data—`flat*`/`pair*` yielded no gains and `flatglyph` regressed `short` (+2.1%). However, because those arms retained status/out-pointer returns and did not isolate metadata inlining, the experiment only ruled out scalar marshaling, not the actual `short` boundary cost.

3. **Triplicating `line_glyph` raises authoring and divergence cost for low payoff.**
   The 16-bit guard and `ZERO2`/`ZERO4`/`ZERO8` math are algebraically sound (preserving `-0.0` and NaN payloads). Still, maintaining three full-field hashing paths in both K and Rust invites silent hash drift, bloats `line_glyph` (inhibiting inlining), and already shows implementation skew: K chains `octet(...)*%ZERO2*%ZERO4` (extra multiplies if unfolded) where Rust folds `P.wrapping_pow(3)`.

### Recommendation

Reject the narrow 16-bit path and do not change the compiler calling convention yet. Keep typed records and the current ABI, then run a split-import diagnostic on `short` and `rich` (mirroring the replay split) alongside an ABI-matched Rust control (`#[inline(never)]`, status/out-pointer) to isolate whether the +11% `short` gap is metadata crossing or K codegen. Stop if remaining parity loss is purely the intentional FFI boundary.
