# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/windowcode46.txt, SHA-256 d5c31fa6b0bcdd0b3e071b831c063fe192e1a88da2778ec9b53f91335e441f63

**Correctness.** No definite encoding or scanner arithmetic defect found. The chunk masks, scaled offsets, base invalidation, tied vector operands, reduction lane tracking and K tail arithmetic appear consistent. The validator establishes matching footprints and defined operands. It does not establish functional equivalence.

**Validation gaps**

- `test_scan` never executes `high64`, a failing `high16`, or an overlapping tail. Replace the final OR’s second source with `v0` and put `0x80` at byte 63. Validation should succeed, differential execution should trap, and the caller’s sentinel should survive.
- The C substring assertions cannot establish dominance in linked code. Differential execution can return through the portable reference before reaching the native guard. Test native-only helpers independently with protected boundaries, every short length, alignment and schedule. Inspect linked leaves, blocks and inline callers.
- Exercise all 33 schedules with an order-sensitive Rust oracle. ASCII’s commutative reduction conceals swapped loads. Independently verify instruction words, tied destinations, unsigned maximum values and every byte position.
- The assembly scanner drops the portable scanner’s certification declarations. Document the remaining proof boundary and verify ownership, allocation, bounds and status behavior independently.

**Performance evidence.** Compare optimized Rust `is_ascii`, explicit NEON with equivalent unrolling, portable K and the actual shipping hybrid, including dispatch, chunking and fallback. Match optimization settings and caller visibility. Measure paired uncertainty, code size and memory. Three long literals among 836 cannot establish application benefit. Collect dynamic call distributions and integrated timings.

**How K could win.** Prioritize inlined short paths and overlapping two-load checks for 17–31 bytes. Test 32/48-byte reductions and load scheduling against optimized Rust. Inspect whether inlining eliminates redundant tail construction and status branches while preserving guards, memory clobbers and failure semantics.
