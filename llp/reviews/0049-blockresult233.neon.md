# LLP 0049.017.012.000, Independently checked labels — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent implementation assessment. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockresult233.txt, SHA-256 af59027d9921e4880c4aa58318e22d9fcf231201b75cc03c264d02ef2e76c389

**Verdict: Keep** (advisory; no ratification). The revision resolves the panel and code-review issues cleanly. `Blocks.lean` proves the prefix and every header against one fold using the lexicographic measure `remaining * (L + 1) + phase`, arbitrary high halves, and full status checks. `Diagnose` now retains all other transfer predicates during failure-only replay, and the harness verifies per-chunk pairs before timing.

**Correctness blockers:** None in the kernel proof or revised diagnostics.

**Limitations:**
- `handoff.lean.in` models caller wiring rather than verifying Rust caller instructions.
- Global 256-word / 1,024-step ceilings block per-label proof caching.
- Preliminary timings ran under concurrent proof load and omit isolated per-arm replay time/RSS.

**Rust comparison challenge:**
- On short/medium `reader` inputs (`n=0..17`), `dispatch` and `stair` lose decisively to inlined `rust` and `inline8` (18–21/21) due to C-ABI call overhead.
- On long `chain` inputs (`n=257, 4096`), `dispatch`/`stair` beating `rust` and `fused` indicates an under-vectorized Rust control rather than a structural K win; add an intrinsic-fused, LTO-inlined Rust control before claiming parity.

**Outperforming Rust with identical guarantees:**
- Add proved derived-address `keep` facts to enable post-index/offset `ldp` loads, removing `stair`’s repeated `add x6, x0, w4, uxtw #2` address math.
- Certify writer→reader as one multi-phase entry (preserving the exact write-then-read trace) to eliminate the intermediate ABI boundary.

**Most valuable next general-purpose step:** Per-label proof caching keyed on normalized trips (replacing global expansion budgets), followed by isolated timing reruns.
