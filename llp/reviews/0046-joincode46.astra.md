# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joincode46.txt, SHA-256 1f07c70ef25d558ae0ce7563a9ef96c40b7604cc84f2e31a03ca1f44fa594416

**Three material validation gaps.** I found no definite semantic regression in the supplied compiler diff.

1. **High — Native composition remains unproven.** `direct.rs` checks generated C attributes and an assembly substring. Both `parts` and `fields` contain that instruction, so the test could pass if `parts` silently reverted to portable code. The only local `decode` caller uses a constant. Add a runtime-input batch caller and inspect linked instructions and transfers in both the exported decoder and batch. Inject a differential mismatch in an unused field on instruction two. Assert failure, unchanged public sentinel, and previously committed scratch.

2. **Medium — Cache correctness tests can accept errors as duplicates.** `test_use` checks `not repeat.distinct`, but every error also returns `distinct:false`. Require successful status and final PC for both valid streams. Add duplicate-then-truncation, exact error wire, all 256 indices, and exhaustive wire-spec validation, including compact encodings. The packet supplies no evidence that the seven normalized opcodes cover precisely the required final operands.

3. **Medium — Predicate and diagnostic coverage is incomplete.** The new lowering test covers guards and returns, but omits argument classification. Compare `consume(flag:row.op in (1,2))` against explicit equalities, including a short-circuited checked read. Assert the private-result repair hint and absence of private type disclosure. The malformed-membership diagnostic still recommends only a name despite accepting a field.

The shared emitter preserves native validation, forced checks, and named recursion analysis by inspection. Add combined-mode recursion and successful trusted CLI tests to guard against dispatch regressions.

**Rust comparison.** Separate shipping cached-row checks, shipping decode-plus-check, and optimized allocation-free typed and table-driven walks. Match error precedence, retained outputs, optimization settings, and call boundaries. No timing evidence establishes parity.

To beat optimized Rust, try encoding cache eligibility in the existing decode descriptor and using four `u64` seen words. Preserve checked indexing and continue decoding after duplicates. Give Rust the same optimization, then measure paired runtime, stack traffic, code size, and integrated cost.
