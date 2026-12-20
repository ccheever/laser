# LLP 0049.017.013, Checking callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/register248.txt, SHA-256 eed6f8bb2ef5e1e65a81a46c7b05d8c53b5381a8bbb4c0ac50078cdfcdd7aee5

**Blocker — performance attribution.** The supplied run establishes linked equality and correctness checks, but contains no held timings. `contrasts` omits checked K versus expert, ordinary, straight, matched Rust and the LLVM copy. Add those paired contrasts in both placements. Without them, the experiment cannot quantify the remaining schedule gap or distinguish placement sensitivity from algorithmic gains.

**Correctness.** Keep the biased counter and modular normalization. The threshold theorem correctly requires a nonwrapping subtraction before deriving an unsigned interval. Withdraw the earlier pair-bit and UBFM objections. The revised masks address both.

The arithmetic example establishes a single transition and quotient identities. Its comment overstates what it independently proves about execution. Connect the decoded `SUBS` and branch to an inductive trip-count theorem, or narrow the comment. Mutate `HS` to `HI` at length 16 and verify that schedule equality fails even when scalar cleanup preserves results.

Both MLA evaluators share their implementation. Add an independent wrapping scalar oracle covering every operand-alias partition, indexed lane, overflow and missing source definition.

**Generalization.** Represent pending stores and processed prefixes as explicit loop invariants. Prove aligned-down accesses stay within the original view and overlapping tails consume original values exactly once. Then experiment with interleaving independent prefix chains and delaying stores to reduce dependency stalls while preserving ownership and fuel.

Keep optimized Rust and expert assembly as distinct controls. No shipping Flowline exists, so withdraw any shipping-performance inference. No ratification.
