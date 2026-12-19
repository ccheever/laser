# LLP 0049.017.010.003, A ranked rule at loop headers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/assess187.txt, SHA-256 b811226f55e7185e3363219aea8574f03671ba927d71bb1e3d89c296514036d0

**Verdicts:** ranked rule keep (private); Willow keep as non-regression only; Trail proof revise.

**Logical problems**
- Rejection evidence sits below the claim: `noCycle` refutes one synthetic `Loop`, and the real-word mutations (`early`, `shortened`) use concrete `checkWith`, which this RFC rules out as proof. Add `¬Closed` on mutated Trail words.
- `receipt` is a definition and `preserve` holds for every `price`, so it is never derived from fare's store.
- `after` infers pop versus push from log emptiness; this fails for multi-store segments.
- `stored` has no global frame; text preservation is a special case.
- Feed's specification is portable K, anchored to the brief only by (5,3)/27.

**Ranked rule.** Every real client has one header and one terminal PC. Next: well-founded rank, then a four-wide main loop plus scalar tail with distinct exits.

**Willow.** `drain` is unchanged, but +515 bytes and the first-run file was slower in all four pairs: no size or timing credit.

**Trail.** Hold until last0/last1 check. Add a call-sequence invariant; the measured feed-fare-feed-fare workload and shorter-prefix reuse are uncovered.

**Scope**
- Rust: only the slow one-ID body is proved (up to 4.2× tuned Rust). Exact-log equality forbids elision the brief permits, so an "every append" rematch handicaps rivals for a proof-method constraint.
- ABI: `args` is hand-asserted, never derived from the C prototype.
- Memory: aligned word cells; no byte-level aliasing.
