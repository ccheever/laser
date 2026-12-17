# LLP 0049.001, Split loans — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/splitcode107.txt, SHA-256 b4d11756baca1b2d17ed15e2a91a5faad6e4a4f156426b2edfb043d0dd089bf6

**No definite aliasing violation found in the supplied diff.** The immediate-parent comparison, rejection of unknown cuts, and preservation of ancestor locks look sound under the stated lowering invariants. Three gaps deserve attention.

1. **High — Stable-cut proof depends on enforcement elsewhere.** `Cut::stable` trusts `!is_mut` and `ParamMode::In`. The supplied call checker does not itself reject passing such a local to an editing parameter. Verify that earlier lowering rejects both immutable bindings and input parameters in this example.

   ```text
   let k=as_u32(1)
   return call(edit x:s.tail_mut(k),
               mid:change(edit k:),
               edit y:s.take_mut(k))
   ```

   If accepted, the suffix starts at 1 and the prefix ends at 2. Both contain element 1 despite identical `LocalId` facts. The existing mutable-variable rejection does not establish this invariant.

2. **Medium — Loop test can pass with broken suffix writeback.** `test_loop` eventually overwrites every suffix sentinel with 44. Dropping every `b[0]=33` would still pass its final assertions. Check the parent after each iteration in a scope where both loans have ended, against an independent expected array. Add a `continue` path and an early return after both writes. Compare Pilot and native results, including nested descendants with nonzero offsets. The supplied Pilot excerpt ends before the general slice writeback and ancestor-offset propagation.

3. **Medium — Missing adversarial sibling and lifetime cases.** Keep two shared prefixes of lengths 2 and 3 live, then request an editable suffix at 2. Require rejection in both prefix declaration orders. Also test an outer shared copy used on the next loop iteration after an attempted parent edit, and shadowed immutable cuts with different values. These distinguish pairwise compatibility, backedge liveness and resolved identity from simpler successful splits.

**Rust comparison.** The 9,100 cases establish useful functional evidence, with no performance conclusion. Compare safe optimized `split_at_mut` plus zipped iteration with unrestricted inlining, equivalent isolated calls, and shipping Rust on actual solves. Match early exits, partial writes, allocation and fuel obligations. For K, compute the minimum length once, use a single countdown, and schedule `b+r` alongside `a^word`. This removes the extra left load and a loop branch while preserving checked extents and ordered stores. Measure paired timings, uncertainty, code size and memory before claiming parity.
