# LLP 0049.017.010.002, Passing exits to machine helpers — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/exitfinal180.txt, SHA-256 868c1cedbe3fb92e0b8ce827a0379fb0faa3e81ddf917ea079cea4736d6245d5

**No material correctness or authority defect found in the supplied revision.**

- **Branch identity.** `check_exit` verifies the decoder-supplied destination and conditionality. The fixed-bit masks correctly preserve predicate, CBZ/CBNZ polarity, W/X width and tested register while excluding displacement bits.
- **Scalar flags.** The previous false-acceptance finding is incorrect. `Entry::parse` rejects every entering non-preserving frame before instruction processing or `FrameCheck::step`. Nested declarations cannot bypass that gate.
- **Edge authority.** Enclosing output and connected-input obligations hold at each escaping prefix. NZCV unwinds inner-to-outer after refinement. Edge ordinals distinguish taken edges from coincident fallthrough, and producer intervals prevent stale results across reentry. I found no interior-entry bypass.
- **Rust.** The supplied disassembly confirms the two-copy loop from `0x24` through `0x9c`, including both lookup/store sequences. `twice_u32` retains additional range checks, so it remains a structurally asymmetric control. The revised placement checks identify the actual loop.

The linked rejection and inspection boundaries remain intact. No new production selection or loop authority is established.

Read-only review of supplied material. I did not independently execute the tests or reproduce the links.
