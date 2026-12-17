# LLP 0047.010, Laser K from first principles — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/principlesrev101.txt, SHA-256 b226ac731393a7076ca8d6af85ea1ea4323778e83d6e85420202d06a86ae0a13

**Verdict:** Do not ratify; hold the 5-day parallel checker tests until one prerequisite correction is made.

**Comparison flaws & Rust parity:**
The fourth-trial comparisons conflate language, algorithm, and layout. Dense K beats dense Rust (`rows_rust`) by 3–4% but trails skip-based `rows_tuned` by 32–34% and `rows_uncapped` by 37–39%, while compact `live_specialized` beats K by 13–15%. Shipping Rust is promised as a gate yet omitted from the results. Worse, guarantees are asymmetric: safe Rust proves memory and bounds safety automatically, whereas K verifies only credit/termination and leaves machine-to-K semantics and the private ABI unverified.

To beat Rust *with the same guarantees*, K must: (1) match the skip algorithm cleanly (separate pass 1, scalar dirty flag instead of per-row `umov`, elide clean stores); (2) prove away safe Rust’s residual slice bounds checks in `other()`; and (3) unlock compact cross-boundary layouts under verified ABI and memory safety.

**Checker speed impact:**
Checker design may have **zero speed impact**. Runtime is dominated by algorithm (32–39%) and layout (13–15%). Notably, the exploratory skip K listing (timing pending) already avoids Step 1’s branch-reordering blocker, suggesting the current checker is not what blocks matching `rows_tuned`.

**Discrimination, stop conditions, and trusted boundary:**
- *Discrimination:* Day 1 (Step 1 only) tests solely whether path-sensitive credit tracking is cleaner inside or outside the compiler. It cannot discriminate speed, value/aliasing/return scaling (Steps 2–3), or frontend soundness (Exact3).
- *Stop conditions:* Soundness stops (wrong answer, bad return) are largely unexercised in Step 1, and no TCB or rule-count ceiling gates Day 1. One held-out forward traversal weakly guards against brittle heuristics.
- *Trusted boundary:* Keeping a graph untrusted helps little while machine-to-K equivalence, memory bounds, and the private ABI remain outside the proof boundary.

**Material blocker & single most valuable correction:**
*Blocker:* Spending five engineer-days on checker architecture while performance attribution remains confounded and Step 1 lacks a complexity/TCB cap.
*Correction:* Time the exploratory skip listing against `rows_tuned`, `rows_uncapped`, and shipping Rust first, and freeze the Step 1 packet with an explicit TCB/rule-count stop condition framing the parallel tests strictly as an ergonomics/soundness experiment, not a speed bet.
