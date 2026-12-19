# LLP 0049.017.012.002, Independent edits under a single loan — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/editcode235.txt, SHA-256 3aab7fd6fbf62f3f800483d77a6629c56121cbc33b6d399b5fa9238b3f3f870d

**Verdict: Hold experimental integration pending one scope fix.** No ratification.

### Blocker

`explore` erases `.basic (.jump dst)` by recursively continuing at `dst` without emitting a `Trip` boundary. Consequently, `arrange` can commute reads across an unconditional branch to a non-header label. This violates the stated prohibition on exchanges across branches, even though `Commute.Equivalent` still holds.

Add a regression inserting an unconditional jump between the grouped loads and stores in `mwide`, targeting a non-cut label. Preserve a normalization barrier through exploration and prove its execution transparent. Retain the existing positive example.

### Other findings

- The directional `Log`, sample-stability checks, word-width separation proof and continuation induction look sound within the supplied abstraction. Widening span search appears safe because span movement has an independent execution proof.
- Address consumption removes shadowed bindings. Edit authority and range permission are both checked. Test nested helpers omitting the original root effect, including an address register that previously held data.
- Carried-word substitution is justified by established facts. Test reordered carry declarations, multiple accumulator components and stale broadcast lanes.
- Require negative linked-demand tests with identical words but missing or mismatched permission. The packet establishes build-time agreement, while runtime caller binding remains explicitly unverified. Exercise scalar `str` alongside both Q-store forms.

### Performance advice

The historical 1.81–1.89× gap cannot establish the revised schedule’s competitiveness. Compare shipping Rust separately from optimized external, inline and matched-intrinsic implementations. Treat fused Rust as a separate algorithmic baseline.

Try two independent address registers, earlier address formation, interleaved XOR scheduling and a four-cell vector tail. Preserve address consumption and event ordering. Report paired uncertainty, placement sensitivity, memory costs and integrated timings before claiming parity.
