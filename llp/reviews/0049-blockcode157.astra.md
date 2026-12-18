# LLP 0049.019.004, Block facts — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/blockcode157.txt, SHA-256 147876de0f21dbdf658ffb7832a8cc17e9ed6153b0bae3f83b6b95514aa9a333

**Verdict — keep inspection only.** The scalar factorization is promising. Three correctness gaps remain.

- **High — `walk` models XZR as writable.** Its ADR, ADD, MOV and CSEL paths bypass register validation. After computing `w2 = input & 1`, insert `mov xzr,x2` followed by `mov x3,xzr` and store `w3`. Lean can prove parity while hardware stores zero. Rust currently rejects the write, so this is an independent replay failure. Enforce architectural register semantics in Lean. Also protect X30 across RET.
- **High — `Jump.ok` accepts incomplete certificates.** Delete one CSEL route and its corresponding target. The remaining route can still prove `Covered`. Likewise, `chain` checks operand identities without establishing execution order or absence of intervening clobbers. Require replayed reaching definitions and predecessor coverage before promoting this evidence. Add certificate mutation tests independently of source inspection.
- **Medium — Rust accepts reserved encodings.** `decode` accepts `0x52c00000` as a zero-producing W MOVZ despite its invalid halfword selector. Reject invalid width/shift combinations and test mutated words directly.

**Proof scalability.** Rust deduplicates offsets, while Lean `sums` enumerates their Cartesian product. Repeated binary additions can have linear distinct offsets and exponential replay cost. Use a checked, deduplicated sum recurrence and share decision-tree continuations.

**Performance.** The 19-word Gray-code case tests expressiveness. Compare parity against fused Rust’s single AND. For search, benchmark equally validated, inlined Rust with tuned SIMD tails and identical input distributions. Hoist representation checks using preserved ownership predicates. Measure paired integrated timings and memory before adoption.
