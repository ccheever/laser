# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode294.txt, SHA-256 6bec64797d1c0c02df2aa6ab0cf84dcb67ea21c12575fb8d0a1a0af676b80b7c

Two verification blockers. No implementation defect established.

- `unsigned_arm_revisit_keeps_the_full_range` accepts any unsigned havoc triple. An unrelated local could satisfy it while the arm retains stale facts. Assert the expected binding IDs and bounds for both nested mixed arms and the loop arm, plus opaque fallthrough.
- Removing `Width.Offset(raw)` leaves `raw` undefined. That test can pass even if ignored payloads become legal. Use a constant-return arm and assert the intended diagnostic. Add rejection of a typed `u32` passed to `Signed`.

No equivalent Rust measurements are supplied. Benchmark matched checked arithmetic and invalid-tag behavior. K could inline `widen` and eliminate known-constructor dispatch while preserving single evaluation, overflow traps and validation for unknown tags.
