# LLP 0049.017.012.000, Several source steps per visit — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/groupdone230.txt, SHA-256 dcd7b46af1872f1ea35ce0140786403e3618a2ced110e39fcf403e463b34f865

**Verdict: No remaining code blocker.**

**Soundness & Fixes:** Both prior regressions are resolved. `Sums.canonical` now runs `norm` before `reduce`, fixing bitwise-identity reordering. `Group.sums` drops singleton zero-padding, and `loopcheck.lean.in` retains `follows` for direct carries, preserving 7- and 8-doubling compatibility. `decision.rs` aligns diagnostics with Lean by requiring `State::Threshold` (`cmp wA, #k`, `k > 0`) before `b.lo`/`b.hs`, and `model.lean` updates the NZCV comment. `Group.walk_ok` and `checked_run` soundly enforce strict progress (`used`), non-underflowing splits (`lo < k ≤ hi`, `0 < lo`), zero-remainder exits (`hi == 0`), and ordered memory events with no new axioms.

**Tests:** Negative controls cover polarity flips, wrong/zero/register thresholds, flag reuse, reordered store/read, omitted carry reductions, zero-progress backedges, and `Control.lean` decoder/charge bounds, alongside 1,163 runtime cases and 24 jointly proved handoff pairings.

**Rust Comparison & Beating Rust:** `writer stride` matches `iterator` (~1.00×) and `reader four` beats scalar `narrow` (0.86–0.92×), but `reader four` trails vectorized `grouped` (1.89×) and `iterator` (2.69×), and `chain both` trails `fused` (1.31×). These rivals have unequal freedoms: `narrow` uses `ldp`, `grouped`/`iterator` use NEON, `fused` eliminates a memory pass, and no shipping Rust analogue carries these proof guarantees. To beat Rust with the same guarantees, model `ldp`/`stp` and 4-lane NEON ops as 4-step `Group` bodies with proven lane-wise equivalence, and support proven loop fusion—matching peak SIMD throughput while avoiding LLVM's vector-prologue overhead on short/odd lengths.

No ratification.
