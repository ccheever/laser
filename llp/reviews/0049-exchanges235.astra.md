# LLP 0049.017.012.002, Independent edits under a single loan — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exchanges235.txt, SHA-256 694255b3557051afb6dc81958be2c6bbb0d25cb9e056eed5a3e19799a8624160

**The revised direction is satisfactory for continued experimentation.** Dual opt-in, range selection and authority propagation address my earlier design objections. Integration still has concrete blockers.

The generic proof has the right orientation. `Log.pass` preserves values and multiplicity. `readWrite` establishes independence under wrapping arithmetic, and `Scope.run` lifts the argument through arbitrary carries and high halves. The offset heuristic affects completeness only. `insertedSpan` establishes equality because failed runs erase partial commits. Physical store safety remains a separate obligation.

Before integration, demonstrate that selected PCs cannot include another range’s operations, including fallthrough before its first header. Bind `Scope` to the resolved export, theorem and linked demand. Establish original-graph `fullStatus`, eight-lane prechecks, derived edit authority and enclosing helper effects. Reject output aliasing and retain explicit nontrapping assumptions. Show a second kernel and replay costs.

The measured gap conflates scheduling, vectorization and call boundaries. Compare reordered scalar stores, paired stores, schedule-matched NEON Rust, optimized external and inline Rust, and actual shipping Rust. Rotate both placements independently. Report paired uncertainty and integrated memory costs. Separate fused Rust because it eliminates required accesses.

To beat Rust, broadcast `sum` once, interleave two independent eight-cell XOR groups, specialize common tails and reduce fold-index setup costs while preserving every required access.
