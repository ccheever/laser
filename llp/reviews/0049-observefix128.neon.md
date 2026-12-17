# LLP 0049.012.007, Observed results — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/observefix128.txt, SHA-256 86ce326e3c3bfc7321c2f2003e0d92d988db5df4bf49da0a2190933de972442d

**Independent follow-up review — no ratification.**

**Raw-equality leaks:** None found. `sameBranch` quantifies `yes`/`no : Option α` outside the bound word, `zeroTestN` never emits raw equality, and `decode_zero` checks actual portable decodes.

**Concrete issues & controls:**
1. **Replay & fallback regressions (`compare.rs`, `observer.lean.in`):** Any non-empty `tests` prepends a 150k-step `try` prepass under the shared `1.1M` heartbeat cap and weakens final `rfl` to `with_reducible rfl` even when the prepass fails. Furthermore, the fallback path omits `@OBSERVATIONS@`, while the prepass withholds `@DEFS@` (reductions) and `bind_assoc` until pass two—so callers needing reductions or `checked_prefix` before a zero test cannot close. *Control:* Keep original `rfl` on fallback, test mixed reduction+observation callers, and track heartbeats.
2. **Proof coverage & RFC gaps (`observations.rs`, `observation.rs`):** Receipts log theorem *emission*, not use by `model_eqN`. End-to-end negative tests still omit lane-dropping, wrapping-sum cancellation, raw-helper-as-root, and `totals == 8` (64-lane `omega`) stress; the global 32-theorem cap can still starve later roots. *Control:* Add those tests and record per-root tactic application.
3. **Generalization limits:** `follows` misses `let z = x == 0; if z` and helper-wrapped tests; `ZeroInputs` sorts without deduplicating (`a | a` vs `a` misses); `zero_inputs` excludes `umax`/masks/thresholds.

**Rust challenge:** The passing 4-word packet shows no runtime win; tuned Rust (`vaddlvq_u8`/`umaxv`, inlined) emits the same instructions without boundary cost. Benchmark paired live Ibex3 vectors against matched, tuned, and shipping Rust. K could beat Rust with equal guarantees by proving loop-level widened reductions (multi-chunk unrolling, deferred scalar transfers/branches) that safe LLVM cannot rewrite. Rust stays in production.
