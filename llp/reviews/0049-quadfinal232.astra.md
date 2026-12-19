# LLP 0049.017.012.000, Four word registers at the cut — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/quadfinal232.txt, SHA-256 37145697c16e7308c53e57dae7f2a725877f1cbe73892a02944848c895b61a0c

**Grade: Approve the compiler change.** No correctness defect or must-fix regression gap identified in this packet.

The source-index simplification is sound. `Sums.simplified` preserves 32-bit evaluation for arbitrary inputs and samples, and `checked_run` explicitly uses that equality to establish the next index. Remaining-count arithmetic, sample freshness, machine expressions and decision budgets retain their existing checks.

The 16/17 fixed-offset boundary, unchanged repeated-increment limit, post-substitution budget test, maximum-length extent checks and both SUB operand regressions address the earlier concerns.

One nonblocking improvement would strengthen the boundary test. The generic refusal at 17 establishes rejection but does not isolate the 256-node limit as its cause. Add a direct assertion on the offending expression’s charge.

**Rust comparison:** The historical 2.63× result establishes no performance conclusion for the new schedule. The supplied intrinsic control matches Duo’s two accumulators. Add a four-accumulator control, inspect emitted instructions and compare against unrestricted optimized Rust using paired measurements, uncertainty and memory costs across short tails, hot arrays and streaming inputs. There is no shipping counterpart.

**Speed opportunity:** Add guarded eight- and four-word remainder paths to the sixteen-word reader, reducing scalar iterations and redundant vector-index updates while preserving extent, event order and reentry proofs.

Retain Rust. Linking and timing remain outstanding. No ratification.
