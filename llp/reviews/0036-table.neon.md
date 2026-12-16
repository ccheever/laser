# LLP 0036 grapheme boundaries — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.
**Input:** Laser-Text.d2IiQh/panel/table.txt, SHA-256 7cf88be09fe1d2651983b26e999929638d3d3678e7ec5316d4af7b48d4a86a60

**Direction: Proceed with the experiment and both RFCs; defer production adoption.**
Both RFCs are minimal, reuse Beam’s `is_pub` and `ConstVal::RomBytes`, and eliminate the caller-supplied table. Defer inlining defaults and a UTF-8 type until the validating Rust control lands.

**Correctness:**
- *Exact3 vs. Unicode:* Exact3’s `linker` omits GB9c’s preceding-Consonant check; clearly separate reference agreement from Unicode conformance.
- *Magic constants:* `property()` hardcodes `112` pages and `4352` directory bytes. Emit these alongside the ROM literal to prevent silent table desync.
- *0036.000:* Hiding non-`pub` `@export_abi` functions before bridge validation is sound if hidden code stays verified and emits no C symbols.

**Syntax & Ergonomics:**
- `const TABLE: Slice[u8] = b"..."` is clean, but a 33 KB escaped literal (~132 KB line) may stress the K parser, formatter, and C emitter; watch compile time.
- Gating script exports on `pub` avoids grammar bloat, though it conflates K-module sharing with script-ABI compatibility—fine for now, worth revisiting for multi-module kernels.

**Ownership:**
- Moving the table into module-local ROM fixes the main trust/ownership flaw: callers pass raw UTF-8 without frame copying.
- Native `edit offsets` ownership is clean, but exact scalar-sized scratch requires a pre-pass unless already known; include that cost in timing.

**Performance & Beating Rust:**
- K trailed fused-table `&str` Rust on all 8 workloads (26–50% on offsets). Even with an ASCII fast path and 10–17% inline gains, K pays UTF-8 validation and bounds checks that `&str` Rust avoids by type invariant.
- Without weakening guarantees, beating fused `&str` Rust across all 8 workloads is unlikely. Matching or beating *validating* `&[u8]` Rust is achievable and the fair bar.
