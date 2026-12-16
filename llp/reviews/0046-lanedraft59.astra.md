# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanedraft59.txt, SHA-256 e3a0ff473bb4770c0d50b95876e802584ca6e8f9bcb2085ba1a7e91d485a1436

### 0046.034 — Named lanes

Require one early-clobber binding and snapshot per physical vector, with field mapping by declaration order. Test `high v7.d[1] tag x2 low v7.d[0]` with asymmetric high bits and x2 also serving as an input. A later partial write to v7 must invalidate both lane results. Reject out-of-range register names before packet encoding, since x16 would otherwise encode as v0.d[0]. Preserve scalar leaf restrictions and integer inspection.

### 0046.035 — Explicit stores

The proposed x8 base collides with the supplied transfer’s first input. Test x12 and measure register pressure. Reject W-base writes, base-as-data, signed negative STP offsets, writeback and suffix lengths exceeding program length. Test Q stores at addresses eight modulo sixteen. Check actual C offsets, size and alignment statically.

Repeated sources conflict with the existing `Nodup` output check. Give stores a separate validation path. Decode exact opcode masks and reconstruct declaration order independently of reported sources.

### Shared obligations

Lean establishes symbolic values and decoded coverage. Ownership must separately establish exclusive, valid, disjoint storage. Direct stores require every possible failure before the suffix. Bypass the existing unconditional `*out_ret = result` or it can overwrite the assembly result. Differential execution needs private scratch and unchanged destination canaries on bounds, reference and final-field failures.

Inspect linked callers and callees for actual argument placement, spills, copies, store order and status handling. The four-word trial establishes neither eight-word equivalence nor integrated speed.

### Performance

Compare optimized Rust with identical borrowing, alias guarantees, guards, inlining opportunities and live sets. Price the thin-pointer boundary separately. Preserve shipping Cargo and unaltered rebuild comparisons to expose build effects.

Try inlining the vector computation into the loop, retaining intermediates across consumers and interleaving independent loads with BIC/ORR. Give Rust equivalent opportunities. Measure call counts, paired timings across both link orders, allocation and peak memory, proof and compilation costs, and disk use. Require the proposed confidence bound per primary workload. Retain Rust while unresolved.
