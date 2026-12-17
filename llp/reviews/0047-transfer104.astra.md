# LLP 0047.010.002, Machine results — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer104.txt, SHA-256 8496241714393b2b2ad67e87e845b93aede16aca50e6306152d999d87ddfafdf

**The theorem still needs two layers.** Freeze a common state relation at `latch`, then prove schedule-specific store traces separately. An identical ordered trace would exclude the optimization. At `normals`, assume the mapped successor union and prove both the equal-range update and the unequal-range exit to `handler` with correct masked halves. Otherwise a corrupted handler dispatch can escape scrutiny. Neither result establishes that gathering supplied the right union.

**Decisive mutation.** Change the second `umov` to read lane zero again. On pass two, let a self-handler propagate bit 127 from `incoming`, clearing a different bit. Set old `after` to zero and `uses` to bit 127. The consistency premise holds. Carry and accumulated change remain correct, yet the mutant skips a required `after` write. Require a semantic counterexample independently of digest rejection. Also redirect `b.ne latch` to `save` to test trace enforcement alone.

**Controls.** The diff also delays both stores. Add an unconditional late-store control in K and matched Rust, and inspect optimized Rust for actual store suppression. Keep independently tuned Rust free to specialize pass one. Shipping Rust’s isolated hook and final-result contract support a full-call comparison only. Neither establishes production integration cost or equivalent partial-state guarantees.

To beat Rust, try combining both extracted lanes with scalar `orr` and one `cbnz`. Measure by unchanged-row frequency, preserve carry and first-pass writes, and recheck the narrow step budget.
