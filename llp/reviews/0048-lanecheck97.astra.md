# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanecheck97.txt, SHA-256 eb794ea022c9359d3dc645a7656f09e29c442195cea991f4344b1f7b20696226

**No new correctness blocker identified in the supplied diff.** The vector dependencies, narrowing semantics, register-bank separation and join checks appear consistent. The stereo tail’s bias correction works for both admitted modes. The caller’s mode check resolves the earlier concern.

**Remaining verification gaps**

- `wide_transfer_checks_complete_extent_before_mutation` stores the original first 16 bytes back unchanged. An erroneous partial write confined to that prefix would escape detection. Use distinct source and destination buffers with contrasting sentinels, and verify rejected writeback leaves the cursor unchanged.
- The linked mutation tests exercise the linked-listing checker. Add independent Lean negative controls that hold `vectorSource` fixed while changing valid combine, narrow, structure and legacy words. This isolates the new opcode binding from the existing link check.
- The hardware shift sweep validates hardware against C. Run the same corpus through Pilot to expose interpreter-specific discrepancies.

**Rust challenge.** The packet contains a comparison plan, no timings. Include shipping Rust separately from optimized intrinsics, with identical validation, tails, placement and integrated memory costs.

K could substantially shorten stereo using packed `REV32` to exchange adjacent halfwords, followed by signed halving arithmetic. Mode 0 uses `SHADD(a, SHADD(a,b))`; mode 1 uses `SHADD(a, SHSUB(a,b))`. Nested floors yield the required result without widening or deinterleaving. Extend typed decoding, replay and dependency checks first. Give optimized Rust the same algorithm and compare paired intervals.

No ratification.
