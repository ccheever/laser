# LLP 0047.010.003, Two live values — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/twolivecode.txt, SHA-256 b4d9b3b7b7c6da207f208e35bd84f411b8cb65de0e83de63fd17bf3656e0e1b3

**Verdict — the patch fixes the reported false rejection. Complete preservation of address guarantees remains unproven.**

### Findings

- **Correct fix for `braid`.** Recording the resolved root when lowering `rowaddr` removes the accidental dependency on `Instruction.expanded`. Ordinary named arithmetic can now update an accumulator. The root mask accumulates across instructions, and the whole-region write check remains intact. Explicit `rows` declarations retain their separate checks.
- **Blocker — derived-address coverage.** An explicit named `add x.addr, x.root, x.index, lsl #2` previously triggered stability checking incidentally. It now bypasses that check unless `rows` independently protects the root. The packet does not establish whether downstream address proofs rely on that stability. Test root reassignment before and after address formation, including W-register aliases and post-index writeback. Require rejection or evidence that the resulting access remains independently proven.
- **Named bases remain asymmetric.** The existing test deliberately rejects an implicit `rowaddr` using a named base while accepting its explicit ADD equivalent. That preserves the existing restriction but leaves a programmable-control limitation. Resolve the implicit operand’s logical identity from its binding and validate it through placement analysis.
- **Helper coverage is incomplete.** Expansion precedes `rowaddr` recognition, which looks correct. Add tests for helper-generated arithmetic, helper-generated `rowaddr` where supported, and helper writes to protected roots. Existing vector-helper tests do not exercise this distinction.

### Experimental evidence

The 3,288 differential cases are useful semantic evidence. Add assertions for both accumulator identities at the loop header and backedge, exact changed instruction operands after swapping, and independent single-path clobbers. Replay alone cannot establish residency.

The packet demonstrates an experimental ARM64 leaf with portable K semantics. It does not demonstrate standalone native selection or the requested exported `braid` ABI. Record frozen K’s rejection separately from patched K’s result.

### Rust comparison

The Rust generator is an oracle, not an optimized or shipping baseline. Compare equivalent optimized Rust and actual shipping Rust separately, with matched ABI, checks, inputs, early-exit distributions, paired timings, uncertainty, and memory costs.

K could try a guarded paired seed load and schedule the counter decrement earlier to overlap the dependent XOR/add chain. Preserve zero-before-write behavior, exact bounds, and ownership guarantees. Inspect generated Rust first to establish whether either optimization offers an advantage.

No parity or adoption conclusion is supported.
