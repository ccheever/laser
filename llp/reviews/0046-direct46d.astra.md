# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46d.txt, SHA-256 cb93d2475c2f3fcfa8790820d35ba3dd26e487e45ffd5bcca4967e387789c963

**Keep as an experiment. Three conditions block stronger claims.**

1. **Clang constraints.** Bind each argument once with `+&r`, including the x0 result. Exclude bound registers from clobbers and declare every remaining physical write, normalizing w/x and b/q/v aliases. Initialize register variables after all potentially calling expressions. Require 64-bit `uintptr_t`. Inspect optimized output under register pressure. Existing `mix` writes scratch registers before consuming inputs but never overwrites an argument early. Add that case.

2. **ABI and evidence.** The public output pointer may arrive in x2 for a view or x6 for six scalars. Deliberately overwrite those registers and verify result publication, bounds failures and untouched failure sentinels. Preserve the original view for differential replay. Require unique aligned words within independently bounded bridge symbols, reject unexpected calls on the trusted path, and exercise wrong-result controls in both modes. The existing checker assumes a distinct leaf and exactly one direct call. It cannot establish block execution unchanged.

3. **Performance.** The packet lacks the Rust harness, shipping comparison and sufficient paired observations to substantiate 1.6×. Compare equivalent optimized Rust SIMD, identical status/output ABI, and shipping Rust including inlining. Report paired uncertainty, code size and memory costs.

K’s strongest opportunity is eliminating bridge spills and the second call, then amortizing validated bounds checks across batches while preserving loan and failure semantics.
