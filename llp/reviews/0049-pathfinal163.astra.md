# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/pathfinal163.txt, SHA-256 3889ddae2e5589cab746c6387118bbb4af4f776eaf1a1801e9611661655bb245

**Blocking for `Clamp.placed` as a physical placement guarantee.** Unlike Willow’s `Placed`, it omits image alignment and `e.origin + 4*words.length ≤ 2^64`. With `origin = 2^64−16` and `output = 0`, its separation premise succeeds, yet the fifth instruction (`RET`) wraps to the output address under 64-bit addressing. Add both image premises and a rejection test for this witness.

No other blocking issue found in the supplied static review. The departure lemma, checked exits, decreasing rank, replay and counterexamples support schedule reuse within the partial model.

**Performance remains an adoption blocker.** Shifted 65,536-word integrated runs lose 69–73% to tuned Rust. Test an ordered scalar alignment prefix, aligned paired-store body and exact tail, extending the model to prove their combined trace and footprint. Retain Rust pending demonstrated parity.
