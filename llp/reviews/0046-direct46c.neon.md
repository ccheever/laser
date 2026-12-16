# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46c.txt, SHA-256 ac42294deb84861557a56a581ed42a5a5260e8c572f039d13d7c23cad00760ac

**Blockers (.010 and family interaction)**
1. **C linkage bug:** `emit_fn_sig` gates `LASER_ALWAYS_INLINE` on `!f.export_abi` and adds `static`. On `@export_abi decode_inst`, this skips the hint or breaks external linkage. Emit `__attribute__((always_inline))` *without* `inline` or `static` for exported symbols.
2. **Confounded baseline & provenance:** The 0.98× trial recompiled with `clang -O3`, conflating flags with inlining. Retest toggling only the hint, and wire it into `.003`/`.004` recipes plus `.004`'s post-link check to verify the local call vanished while the exported symbol stayed intact.
3. **Cache isolation:** Hash the hint into build cache keys rather than relying on manual exclusion.

**Rust comparisons & beating Rust with equal guarantees**
- **Enforce parity:** Match optimization flags, target CPU, and LTO across Lean K, matched Rust, and shipping Rust; report inlined and `#[inline(never)]` Rust separately.
- **How K can beat Rust safely:** Even inlined, `decode_all` zero-initializes a 40-byte `Instruction`, copies it to `rows[count]`, and repeats bounds checks (`pc >= code.len`, `tail/take`, `bytes[k]`) after checking `n <= code.len - start`. Writing directly into `rows[count]` when `count < rows.len` (staging only at capacity to preserve `.001` error order) and discharging dominated slice bounds in IR beats safe Rust without weakening guarantees.
