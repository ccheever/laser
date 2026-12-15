# LLP 0036.002 private calls — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the grapheme research, RFCs, comparison and source excerpts. Dispositions are in LLP 0036.002.
**Input:** Laser-Private.Zey2z5/panel/private.txt, SHA-256 fb40adccd760a747e434839374fb4dc33578dd2dafdbdfb3f115319b1b7518b8

**Verdict: Hold / Do not implement 0036.002 yet.**

The C-level diagnostic (`hints/summary.txt`) already measured the exact codegen effect of `@inline` on `decode` and `advance`: 12.5–20.2% faster non-ASCII offsets (+36 bytes text), yet K still trails fused `&str` Rust by 15–36% across all offset workloads. Adding language syntax, formatter support, IR bits, and cache-key plumbing just to reproduce an already-known losing result is premature and treats a compiler symptom rather than the root cause.

**Strongest Objections**
1. **Fairness and unattributed boundary cost:** The comparison is confounded both ways. Against `&str` Rust, K pays for UTF-8 validation; against validating Rust (`k/valid`), inlined K already *wins* by 5.6–6.0% on mixed/marks offsets via single-pass decoding. Conversely, both K and fused Rust adapters run an extra `text.chars().count()` pass, zero-initialize `Vec<u64>`, and map `u64` to `usize`—explaining why fused Rust loses to shipping Rust by 44% on ASCII. None of the measurements isolate Rust/K boundary, adapter, and validation costs from the kernel loop.
2. **Compiler symptom vs. root cause:** Clang kept `decode` and `advance` out of line largely because the C emitter lowers every private function to `uint32_t` status returns with `*out_ret` pointers plus 21 unproved runtime checks (Lean proved 35/56). Fixing internal lowering for infallible `no_gc` helpers addresses the cause without exposing backend hints.
3. **Syntax, correctness, cache, and code size:** While `@inline` is syntactically small, preserves ownership/ABI/public hashes, and avoids blanket 2x bloat (Myers, `ibc_cfg`), it omits a recursion check (risking Clang errors or stack blowup) and introduces permanent hint-tuning ergonomics.

**Opportunities to Beat Optimized Rust Safely**
- Add a checked UTF-8 view type across the boundary to match `&str` without unchecked decoding.
- Fuse K's scalar ASCII high-bit scan and `\r\n` scan into one 64-bit word pass; remove the `chars().count()` pre-pass and zero-init adapter tax.
- Prove the remaining 21 Lean checks and emit direct C returns for infallible private helpers.

**Alternative:** Make no syntax change; isolate boundary/adapter overhead and pursue direct internal C returns or checked UTF-8 first.
