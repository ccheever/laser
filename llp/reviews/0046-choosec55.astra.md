# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/choosec55.txt, SHA-256 9b6f2fbf2b8472f1b3fa4b23319839b7c8b7e48ad143cca10d8f040fee638b04

1. **Actual API defect — incomplete declaration validation.** `Proved::check_only` and `emit_portable_blocks` accept an independently supplied variant slice. A caller can omit an alternative before `blocks()` runs, bypassing its validation, record-hint exclusion and contribution to proof identity. The CLI passes the complete list, but the public API cannot enforce .025’s whole-module requirement. Bind the complete declaration list to the verified snapshot before exposing selection.

2. **Actual implementation gap — target restrictions differ.** `machine::render` emits compile-time restrictions for Clang, little-endian Arm64, LP64, NEON, unaligned access and arm64e exclusion. `emit_portable_blocks` bypasses that prelude. The shared host check establishes only architecture and OS. Enforce identical target eligibility for both controls and test rejection under unsupported compiler configurations.

3. **Conditional correctness bug — single-field records.** `register_block` declares scalar `result` whenever there is one output. Record rendering already declares aggregate `result` and subsequently references `saved{reg}`. A one-field record reaching this path produces invalid C. `validate` permits that arity. Whether the parser admits it remains unconfirmed. Test it or explicitly reject it.

4. **Unmet regression coverage.** The identical-packet test never successfully builds the second singleton on unchanged source. Compare all four successful choices’ source, IR, witness and verdict identities. Add malformed unselected register mappings, a wrong selected dead field under subset selection, and mixed views without `--force-all-checks` to verify ordinary check-elision decisions survive.

5. **Performance evidence outstanding.** The passing tests establish no Rust comparison. Give optimized Rust the same independent width computation and delayed field extraction, with equivalent validation and ownership guarantees. Measure shipping Rust separately, including fresh and ready costs. K’s best candidate is portable width computation followed by a proved two-field block after validation. Preserve every subsequent error after duplicates. Require paired full-row and predicate timings, uncertainty, memory and linked-code inspection before claiming an advantage.
