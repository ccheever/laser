# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer96.txt, SHA-256 b13907b2baace9fffdc07cc1e7a77db02b654436b737ca21f833ce65e0e73fd2

**Rust comparison challenges**
- **Buried ceiling:** `intrinsics` (21.6 ns at 960) beats `libyuv` (28.6–29.4 ns), making safe-framed Rust intrinsics—not `libyuv`—the true ceiling (~2× faster than portable K, ~9.5× than explicit K).
- **Asymmetric, non-shipping Rust:** `chunks` and `intrinsics` use `#[inline(never)]`, no LTO, and in-loop `assert_eq!`, unlike `K`/`Expert`. Shipping Rust (LTO, strided frames, safe SIMD crates) is untested. Prose cites portable K vs. safe Rust only at 960 (1.03×), omitting worse ratios at 16 (1.16–1.25×), 320 (1.10×), and 1920 (1.06×).

**Overstatements & risks**
- **Verification scope:** “10/10 portable sites” certifies only wrapping-op safety (`+%`); non-wrapping bounds are mere comments, and `proved=false`/`selectable=false` means no functional proof.
- **Confounded loss:** Missing SIMD (`uaddlp`) dominates the 7–9.5× gap, masking how severely cursor, helper, and fact-propagation limits still constrain K.
- **Masked wrapper tax:** `Checked` looks free at 960 (204 ns) only because `K` is slow; at 16 bytes it adds ~15% (4.44 vs. 3.85 ns).

**How K could beat Rust with equal guarantees**
Rust forces brittle auto-vectorization (2× slower) or `unsafe` intrinsics. K can beat safe Rust—and match intrinsics *safely*—by discharging shape/aliasing proofs statically at callers, lowering typed SIMD from one semantics-to-encoding spec, and proving schedule equivalence.

**Highest-value next move**
Build a unified typed-SIMD and checked-helper semantics core with cross-call proof propagation and fail-closed production selection before adding ad-hoc instructions.
