# LLP 0046.048 and 0049.017.010.003, Trail and store steps — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/path186.txt, SHA-256 fb0e190e95c1c33983c1429719f96ff3f07b449fdd47f61ffc33a73b73f8b1a2

**Shared classification:** Sufficient if `classify` maps `(e, s, op)` to `Option EditStep`, where `.act (.store d a off)` returns `none` *only* when `p = e.output` (delegating publication to `ordinary`) and `some` otherwise (failing if `s.result ≠ none`, misaligned, or overflowing). `Inputs.Same.follow` must also use it, checking `m.w d`, `m.r a`, and `m.offset off`.

**Simplify:** Replace duplicated `match op` blocks in `Path.step`, `Trace.step`, `consume`, `pin`, and `implies` with one `classify` returning `(writes, nextState, valid)` plus `Decidable valid`, collapsing `Trace.implies` and `Trace.pin` to single-case lemmas.

**Falsifiers:** `.store` at `e.output` classified as an edit (or non-`output` falling through); `p = e.output + 4` bypassing `SlotFor 8`; `Inputs.reads` checking `m.w a` instead of `m.r a`; or `run_path` failing to reduce `classify`.

**Rehearsal baselines:** A 14-minute cap penalizes handwritten Arm64 and tuned Rust intrinsics relative to K's kit. Disabling Rust LTO with safe slices impedes bounds-check elimination.

**Faster K:** Cache the top-of-stack ID in a register during `feed` (reloading only on pop), use forward layout with zero XOR mask, and vectorize `fare` with NEON.
