# LLP 0049.019.006, Linked handoffs — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/joinfinal169.txt, SHA-256 210596dbb41e7fbd92e21e3dee3d32b505d3e703442c7d41b48b4201267e99eb

**No substantive blocker found in the conditional handoff.**

- `join` accepts arbitrary matching producer executions through `Witness`. The source and machine share the ordered writes and packed result. The consumer reads the published memory for every search position and compatible incoming state. Arbitrary producer correctness remains an assumption.
- `forward` derives the consumer count from `x8` in the actual modeled state at `RET`, including rejection. The late-clobber control distinguishes successful publication from register preservation. `relay` correctly remains a specified state transformation.
- The second placement replays both proofs, checks unchanged instruction words, and requires both origins to move. It establishes another concrete placement, without establishing arbitrary relocation.

**Minor coverage gap:** `wrong` demonstrates different ranks at 1176 but explicitly proves `¬Called` only for the stale count at 300 and reversed halves. Add the corresponding `¬Called` assertion at 1176 to match the revised experiment literally. The existing publication equality already supplies the necessary argument.
