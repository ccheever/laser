# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday231.txt, SHA-256 a81f8a5f78d20e03cedc5ecd0ff28b0d3730eeddb18980273fb3931326e611e6

## Compiler fixes

1. Restore wasm32 layout builds first. Link a target archive last, extracting hidden `__multi3` only on demand. Reject self-calls after optimization, new imports, displaced shims or masked errors. Compare clean-link time and size against retry. The million high-word checks miss upper-input cross terms. Test both limbs against Rust `u128::wrapping_mul` across carry boundaries.

2. Recover publication and renderer certification. Compare literal and helper obligations at the first failed cutpoint on both pinned and selected compilers. Repair translation before extending Lean. Prove value preservation for unsigned widening from source bounds. `exprValueFitsTy` on the cast only establishes result range. Add `axis < d` after successful unsigned remainder assignment with positive constant divisor, killing stale facts. Never let a postcondition certify its own operation. Require independent replay per deletion. Reject certification for overflow and length three, certify four and six. Track replay time separately from executable speed.

3. Extend native owner slice validation to signed reads and edits independently. Require extrema, empty inputs, overlap rejection and no escape.

## Bounded language trials

4. Try nominal numeric nesting before storage expansion. DashPiece has a concrete join, whereas grid already supports owner arrays. Withdraw unless the join disappears, unrelated identical shapes remain distinct and child layout changes invalidate dependents.

5. Stage capped private records through copies and indexing before projected loans. Reject stale reads after root replacement, lost sibling edits, reordered traps or changed snapshots. Key proofs by root type and ordinal. Enforce whole-root conflicts before folding lengths. Avoid copy-back and inferred disjointness.

6. Defer shared `Arena[i64]` pending another caller. Require aligned initialized storage, eight-byte success, one-byte refusal and no mutation or growth during loans. Defer reordered fields until independent demand justifies preserving source evaluation before declaration-order assembly. Skip generics and ABI changes.

Withdraw extensions made redundant by earlier compiler repairs.

## Performance

Profile resize and append. The 17.1% and 8.4% gaps cannot isolate checking costs. Test passing validated capacity facts through inlining and eliminating redundant copies. Match layout, allocation, call boundaries and failure semantics against optimized checked Rust. Include shipping Rust and repeated controls in paired blocks. Continue experiments after correctness, ownership and baseline measurements. Keep Rust unless every primary section and integrated time ratio has an upper uncertainty bound at most one against both baselines within preset memory limits.
