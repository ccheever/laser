# LLP 0049.003, Machine block transfer — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockcode110.txt, SHA-256 1ec84c05cb84366e2b03e81d7095b0e0f82214e3405e5be15c38ce759fc88f94

## Findings

**Medium — The link refusal has a second failure mode.** `transfer/Refusals.lean`, `link`, replaces word 17 (`mov x4,#1`) with `restore`. The empty-input probe initializes X4 to zero. Even if an erroneous implementation ignored the restore and returned normally, the wrong status would still establish refusal. Initialize scratch to one so the expected status survives, and demonstrate that the unknown link alone prevents completion.

**Medium — The test does not explicitly require changed machine words.** `transfer/tests.rs`, `compare`, checks `first != body` on serialized questions. Changed metadata or bindings could satisfy that assertion with identical words. This particularly weakens the equal-size helper and braid trials. Require a kernel-checked `Direct.trial.words ≠ Replacement.Direct.trial.words`. The existing replacement-specific `inner` and `caller` theorems, shared-text checks and replay hashes otherwise provide meaningful linkage to the new questions.

**Low — Register inference misses implicit output reads.** `BlockTransfer.lean`, `bindings`, derives pins exclusively from `reads`. An identity replacement consisting of `ret` returning an entry-bound X0 produces no pins and cannot establish output equality. Even an explicit rename cannot supply the missing pin. Include the output among candidate reads or record this conservative refusal.

**Low — The RFC understates restrictions and assumptions.** `assigns` quantifies over every argument environment, including invalid and unequal lengths. `checks` independently quantifies over arbitrary agreeing states at every listed cut, including unreachable ones. Consequently, valid domain-dependent optimizations can fail. Document these restrictions, external ownership and initialization assumptions, and that permission equality preserves neither read order nor multiplicity. `Evidence` also permits changing the physical output register.

## Soundness and disposition

No structural blocker identified for the opt-in experiment. Positive progress, exact-length execution, fuel subtraction, paired successor PCs and universal continuation obligations protect against premature exits and incorrect dead hints. Outside links are required at cuts. Caller transfer retains the original dispatch and precondition scope. The permission counterexample appropriately goes beyond visible-result comparison.

This was packet-only inspection. Compilation and replay remain unverified.

## Rust comparison

The optimized oracle supplies differential cases. Neither optimized nor shipping Rust performance is established. Try inlining while overlapping the independent XOR and addition, preserving failure checks, permissions and store order. Measure against equivalent optimized and shipping implementations, including caller costs, early exits, uncertainty and memory. No adoption recommendation.
