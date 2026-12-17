# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/permute98.txt, SHA-256 b863af9f5f3bb3de98661a933e9f6fd5a16a437f1e46e34ba43599b834a44918

**Recommendation — revise before implementation.** The permutation expression improves author control, but the experiment still needs sharper acceptance criteria.

### Blocking checks

- **Permutation identity.** `ZIP1`, `TRN1` and `UZP1` on `.2s` all select `[0 2]`. Substitute each valid encoding while holding the requested opcode fixed. Require rejection even when execution agrees. Test nonzero register fields in templates, reserved arrangements, `EXT` offsets at and beyond the register width, and swapped source registers.
- **Independent semantics.** Generate expected lanes from independently numbered input bytes. Exercise destructive aliases, poisoned upper halves and both operand orders. Check that Pilot, Lean and hardware do not share a mistaken lane-numbering convention. Bridge decoded signed subtraction through floor division to the lemma, including −32768 and negative odd differences.
- **Expansion integrity.** Require nonempty definitions, bounded processing of nested uses, and exact read-before-write masks independently reconstructed from the image. Mutate an invocation boundary, redirect a branch into its second word and replace an `edit` with an overwrite. Verify every affected use after editing a shared definition.

### Scope of reuse

The proposed mechanism is checked textual inlining. Identical expanded words establish extraction fidelity. They establish nothing about `bl`, link-register preservation, nested returns, caller-private state, continuation integrity or callable code size. Keep those as separate experiments.

### Performance controls

The primary lengths exercise only remainders zero and one modulo eight. Add every remainder, especially four through seven, where packed Rust can execute another full vector. Retain the frozen primary separately.

Try interleaved independent packed chains, paired loads/stores and a four-frame vector cleanup before scalar cleanup. Give optimized Rust identical scheduling opportunities and inspect both linked loops. Preserve shape validation, disjointness, exact arithmetic and failure behavior.

Measure unchanged shipping Rust separately in the integrated consumer, including admission, memory and streaming costs. Report paired uncertainty across placements. The existing hot-buffer results establish neither shipping parity nor a performance advantage from extraction.
