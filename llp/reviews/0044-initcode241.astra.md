# LLP 0044, Performance control — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/initcode241.txt, SHA-256 8b31341d6c03b77fd0c789362a0e46a1d6475372b8d9e0216677977a73c2afdd

**Finding — Arena validation is bypassed for mixed constructors.** `arena_slots` returns immediately when it sees `PoolNew` or `PoolInsert`. The fallback accepts `ArenaNew` based only on its budget. Mutating an existing mixed constructor’s arena element from a padded record to `u8` can therefore emit a descriptor with the wrong stride. Duplicate definitions also escape this check. This appears pre-existing, but the proposed rejection guarantee doesn’t hold across paths. Separate definition validation from optimization eligibility.

**Missing regression tests**

- Restart with a live, spilled arena after a trap. The current test frees the spill before trapping, so it cannot detect a leak during restart or session drop.
- Mutate an arena budget to a positive literal with the wrong scalar type, duplicate an arena field mapping, and duplicate a `DropLocal`.
- Cross-link stale native and Rust artifacts after changing only the arena budget. Verify link failure.
- Compile and exercise a previously accepted mixed constructor through allocation refusal, cleanup and retry. Checking `slot->ready` alone establishes little about preservation.

The shown live guards cover both method forms and destroy correctly. `$RESET` and the Rust restart implementation are omitted, so restart preservation cannot be independently verified from the packet.
