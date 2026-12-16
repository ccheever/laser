# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/binddraft64.txt, SHA-256 7adf3b6cb89f6162170895dea8c0bb111eab0a2400d332961f192dbc976ba754

**Require a whole-call refinement theorem before enabling caller elisions.** The draft proves substantial properties of the loop but leaves the connection to the portable caller underspecified.

### Changes before implementation

1. **Bind the entire portable function.** Extract and validate the guards, initial state, loop bounds, stride, lane indexing, row transfer, exit mapping and absence of additional effects from the same typed IR. Row extraction alone cannot justify substitution.
2. **Specify the induction invariant.** After `k` trips, every cursor denotes `hi−4k`, the remaining count is `(hi−lo)/4−k`, the processed suffix agrees with portable execution, and everything outside it is unchanged. Prove termination, defined arithmetic, access validity, exact results and preservation of caller loan facts. Include arbitrary legal scratch-register contents and both countdown forms.
3. **Make proof coverage structural.** Extend `ProvedAssembly` with an exhaustive binding from each selected declaration to its checked words, portable semantics and successful theorem. Emit exclusively from that binding. Reject missing, duplicate, stale or mismatched proofs across mixed selections. Preserve existing certification restrictions and forced-check overrides.
4. **Demonstrate actual caller dependence.** `try_rows` indexes `state` using its length guard independently of `next`. Add callers whose ordinary elisions genuinely depend on a returned value or edited memory, where supported. Compare surviving portable site identities and verdicts individually.

### Minimal decisive falsifiers

- Change portable `while i>lo` to skip the final row while preserving the extracted transfer.
- Use `lo=4, hi=12` with distinct lane values and prefix sentinels. Substitute `hi/4` for the trip count.
- Redirect `cbz` one instruction early, swap store bases, or return one stale accumulator.
- Omit one selected theorem from a successful mixed batch, or exchange two functions’ evidence.
- Change an emitted word after proof construction. Require rejection before emission. Separately detect linked divergence.

### Rust comparison

Matching leaf words isolates little about caller quality. Compare equivalent optimized Rust with identical validation, ownership, boundaries and inlining opportunities, then shipping Rust independently. K could win by carrying state in registers across sweeps and eliminating redundant wrapper work under proved guards. Measure paired integrated timings, uncertainty and memory before claiming parity.
