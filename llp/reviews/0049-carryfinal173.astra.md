# LLP 0049.019.007, Linked callers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carryfinal173.txt, SHA-256 f21c47c15874eed5c019fa688d4abf96fa0588a417d4c3ab4ca05f82e924da91

**No concrete blocking error found in the supplied code.** Linked replay and timings remain pending.

- **Counterexample.** `wrongResult` closes the important gap. It composes actual producer and search executions through `Link.pair`, including publication, memory access, restored frame and return link. Query zero becomes 1176 and produces rank 48 against expected zero. The abstract refusal remains independently useful.
- **Clobbers.** The revised producer leaves scalar x16/x17 untouched. SIMD v16/v17 are independent. Post-indexed x0 writes, NZCV and scalar temporaries are declared. Carry explicitly includes both scratch registers. Removing x16 from the spill union is consistent provided the unchanged search excludes it. Direct-target inspection remains essential.
- **Setup and arithmetic.** Capacity and query survive as low words. The delayed d17 transfer preserves the first prefix in x12. The 25-term bound, retry accounting and packed byte-distance shift are sound.
- **Timing reference.** `used=128` correctly initializes ends through 256, consumes at most 384 advances from index zero, and counts qualifying existing and appended ends, including ties. Storage and checksum bounds look sufficient.

**Remaining coverage gaps.** The undeclared x17 mutation runs only in the early placement. Exercise both for consistency. Ensure ordinary tests actually enter `setup()` because unavailable tooling silently skips them. The new timing workload remains outside the four-case integrated theorem.

Earlier disassembly supports the fused Rust and two-call Gale descriptions only. Draw no instruction-cost conclusions. Keep Rust and compiler `20317613b` unchanged.
