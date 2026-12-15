# LLP 0038, Direct tokens and paid gaps — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the token and gap experiments, tests, proof limits and performance comparison. LLP 0038 records the outcomes.
**Input:** Laser-Restore.B7CNoo/panel/restore.txt, SHA-256 b57148070456c362a5f00e30b50217fab33883cf4c28612af3238f0f9e2809c4

**Verdict — Keep both experiments, revise the LLP, and proceed to the next section once correctness and ownership checks are recorded. Retain Rust for production.**

1. **The algorithmic gains are convincing. K parity remains unresolved.** Matched Rust improves gap lines by 63–64% over shipping Rust, essentially reproducing K’s headline gain. K clearly loses to matched Rust on long tokenization, several restoration workloads and forced lines. Preparation results establish little either way. The matched implementation is a good control, but also benchmark independently optimized, idiomatic Rust free to specialize these transitions. Require prespecified noninferiority bounds on held-out primary workloads before adoption.

2. **Direct tokens need a stronger semantic contract.** The constant-mask theorem and exhaustive resolver tests complement each other well. Neither establishes that bypassing resolution preserves materialization, predecessor state and observable callback order across arbitrary window boundaries. Add differential tests targeting direct-to-special transitions, attachments following directly emitted scalars, and suspension immediately before and after each transition. Make the one-based class mapping and mask capacity explicit compile-time invariants.

3. **Paid windows are the stronger design experiment.** Reusing `gap_cell` preserves a single policy implementation. The cancellation negative control materially strengthens confidence. The detached proof still permits divergence from executable K. Prioritize compositional CheckIr reasoning for pure scalar calls, then prove the packed result agrees with scalar execution. Document the adapter invariant that every non-place omitted cell is an empty box, and check that the returned mark selects an actual place.

4. **Ownership looks economical, with a measurable cost.** The value-only boundary avoids transferring ownership or retaining K references across suspension. K matches aligned Rust’s reported memory metrics, although the line future grows eight bytes over previous K and shipping Rust. Record successful ownership checks explicitly. Keep unmeasured future sizes distinct from zero, and preserve cancellation tests covering partial windows and release-queue cleanup.

5. **Optimize the boundary before extending syntax.** Profile the 122 remaining Thai resolver calls, inspect generated code for inlining and redundant checks, and experiment with larger already-charged resolver batches. For gaps, specialize absorbing states where further cells cannot affect state or marks while preserving every charge. Give Rust the same opportunities. Prototype generated named mask constants and typed packed-result accessors to eliminate duplicated encoding knowledge. Defer new syntax, automatic search and the whitespace tables until repeated examples justify them.
