# LLP 0049.010.000, Check a guarantee through a K call — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/design189.txt, SHA-256 e1625c9731a4a94ea0a14b7f97ca180a1e0b16e323628f5a8dcae67220eab6e3

**Recommendation: Revise** (keep single-IR resolution; fix blockers first).

**Comparisons**
Resolving eligible imports into private copies before site numbering beats **separate proof + site remapping** on soundness: Lean checks the exact IR emitted to C, avoiding trusted site-ID translation and object-binding gaps. Versus **explicit-only grouping**, automatic resolution preserves file boundaries but silently couples consumer rebuilds and code size to provider bodies; a strict per-caller budget or opt-in is safer.

**Correctness Blockers**
1. **Linkage/ABI leak:** Copied providers have `is_pub`/`export_abi` set. Failing to clear both emits duplicate global C symbols in `emit_fn_sig` and pollutes the consumer's `.lsri`.
2. **Proof order:** `positions()` only reorders when `module.closed_calls` is true. Appending providers *after* callers without topological ordering (or prepending with remapped `FnId`s) breaks Lean's callee-before-caller rule.
3. **Cache & attribution:** Since `interfaces()` hashes `.lsri`, warm invalidation relies on `post_ir_hash` seeing copied bodies; ensure `compute_lsri_bytes` excludes private copies, and replay original providers first for accurate errors.

**Rust Comparison**
Drop "Keep Rust in production" as a yardstick—Rust's inlining is an unverified optimization, not proof-carrying contract certification, so it neither validates nor constrains this trade-off.

**Tests**
- `static` linkage on private copies (two consumers, no symbol collision).
- Consumer `.lsri` stability across provider body edits.
- Diamond with colliding local `FnId`/site IDs.
- Warm provider body edit busting consumer `.o` only.
