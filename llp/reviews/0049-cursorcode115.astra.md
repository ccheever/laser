# LLP 0049.007, Independent cursors — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/cursorcode115.txt, SHA-256 8a568344330afc718234bfb56856485e3d8a58381c85603b6ec0fa9cb706f7a8

## Independent review of A

**No blocking semantic defect identified in the supplied diff.** One verification gap remains before landing.

### Required before landing

`Compact.verified` proves equivalence for a constructed `Problem`, conditional on decoding. The packet does not show the instantiations connecting that problem to the generated `Direct.trial` for each shape, or the required caller theorem. `nonzeroTest` establishes predicate equivalence alone. Require kernel-checked proofs against the actual generated questions for both spellings, the helper and the copies. Keep the copies image refused.

### Correctness findings

- **Cast.** `K.widen` correctly zero-extends the low 32 bits. The Rust guard restricts source and destination widths and excludes sign extension. Confirm that no omitted `Cast` field changes conversion semantics.
- **Overflow.** `add32` computes the mathematical sum before conversion. `operands` checks both operand types. Nested checked additions remain unsupported. The invariant `k ≤ i < len < 2³²` justifies the unchecked machine increment.
- **Decoder.** The mask excludes shifted, flag-setting and 32-bit forms. Both register guards exclude SP. Immediate extraction, modular addition, flag preservation and transfer bookkeeping look correct.

### Concrete regression tests

1. Quote actual casts of `0x80000000` and `0xffffffff`. Reject signed extension and nested checked addition inside widening.
2. Exercise `MAX−1 + 1`, `MAX + 1`, and `MAX + MAX` through both `Let` and `Assign`, including eliminated-check IR.
3. Decode `ADD X0,X0,#0` and `#4095`. Verify wraparound and unchanged Z across a subsequent conditional branch. Reject either register numbered 16 or 31.
4. Mutate the helper increment and separately remove its link restoration. Require independent refutations.

### Optional performance work

The safe Rust `get_mut` failure return may retain a branch. Inspect optimized linked code and add the promised safe u32 control. Keep unchecked Rust separate. No shipping implementation exists.

Try checked K with two independent loads before ordered conditional stores, an odd tail and inline increments. Prove both loads precede any potentially overlapping store, preserve self stores and compare paired timings including entry moves.
