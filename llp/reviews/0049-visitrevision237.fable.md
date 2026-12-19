# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design re-review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/visitrevision237.txt, SHA-256 72376c3770b538b1c79d5991ecacabbc3277235b3b2c6b4cec497c0bedb64698

**No concrete blocker to a bounded trial, provided one point is pinned first.**

**Blocker if unresolved**
- **Extent width:** `cmp w3,w1` ignores upper halves. If `Slice.len` is 64-bit at the ABI, the guard is unsound for lengths ≥2³². State a W-extent precondition or check the upper halves.

**Advice**
- Under no-overlap, forwarding `w11` instead of reloading is correct, so rejecting it is conservatism, not a discriminator. "Stale sample" must use pre-write `b`.
- State that 1,024 bounds the symbolic walk, not iterations.

**Rust control**
- Inlined Rust likely vectorizes (`seed − Σ(a−b)` is an exact wrapping reduction), so expect K to lose severalfold. Headline 4,096; 1M is memory-bound and flatters K.
- Use an `extern "C"` raw-pointer entry under the same trusted contract, and confirm no panic paths.
- No shipping baseline, so no shipping claim.
- K should beat out-of-line Rust (no AAPCS shuffles or spills). Against inlined: validated store forwarding, bottom-tested loop, then a validated NEON schedule. Realistic ceiling is parity.
