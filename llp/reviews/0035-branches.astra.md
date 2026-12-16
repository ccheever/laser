# LLP 0035 local branch hints — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the local code generation controls, alternatives, source, RFC excerpts and measurements. Dispositions are in LLP 0035.002.
**Input:** Laser-Branches.rwaBiu/panel/branches.txt, SHA-256 b68a83e53af19fea62094c12543932fd448d7cd82fde3364c21dc5d7e2ced038

**Recommendation: Keep both hints private for LLP 0035.002.** The evidence justifies a targeted emitter experiment. Neither hint has earned an author-facing interface yet.

1. **The branch hint targets too much code.** The expensive speculative multiplies are a compelling diagnosis. Applying an optimizer constraint to every two-arm conditional also affects cheap selects and unpredictable decisions, where branching can lose. An unrelated source edit could silently acquire the constraint. Start with the ID/cluster and offset decisions individually, then together. Verify that the final caller actually skips arithmetic. A branch in the assembly alone is insufficient.

2. **Inlining has a measurable cost and an unresolved benefit.** Removing five calls improved short by 9.72%, while the caller frame grew from 336 to 960 bytes. The integrated layout result remains inconclusive. Moreover, inlining changes which conditionals the backend sees and how it prices them. Keep the factorial experiment. Measure peak stack including callees, spills, text size and integrated time. An export-level switch gives authors little guidance about these caller-dependent costs.

3. **The Rust comparison still needs a local intervention.** The diagnostic link improved Rust by 3.57% too. The resulting tie cannot establish how much a local K change recovers. Retain equivalent optimized Rust with identical shortcuts and unchanged link settings, plus shipping Rust. Give Rust comparable inlining opportunities. Test clustered and shuffled permutations of identical records to separate predictability from arithmetic savings.

**Simpler experiment.** Use a private emitter test configuration keyed by export and verified conditional identity. Reject stale matches. Record source digest, selected sites and emission counts. Preserve certification, forced-check failure behavior and ordinary artifacts. Avoid public CLI and syntax changes.

**Stop rule.** Drop a treatment if linked arithmetic remains speculative, correctness changes, or predefined stack or regression budgets fail. Reconsider author exposure only after replicated gains on a second kernel and integrated workloads establish a selection rule authors can apply without inspecting assembly. Keep Rust until paired uncertainty bounds establish at least parity on every primary workload.
