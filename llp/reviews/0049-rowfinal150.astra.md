# LLP 0049.018, Authoring machine blocks — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/rowfinal150.txt, SHA-256 0f540fecbc8efaa34a6e3275ef77a15f0c202e32b7f53062e123832cdcdfa71f

**Verdict — No material correctness blocker found.** The previous findings are addressed in the supplied implementation.

- **Map diagnostics:** Separate input and result origins now reach interface validation. Tests cover duplicate registers, invalid lanes, out-of-range registers and misplaced maps.
- **Terminal diagnostics:** Fixed suites validate instructions before diagnosing a missing `ret`. Tests distinguish malformed terminals, early returns, incorrect pins and the 64-instruction boundary.
- **Binding locations:** Remapping failures now identify the bind line and retain the original instruction location without duplicating the `K line` prefix. Sibling bindings are compared against their quoted equivalents.
- **Register swaps:** Tests assert actual physical locations and equality with corresponding quoted declarations. The reported differential failure demonstrates that `check-asm` detects an incorrect but valid assignment.
- **Pinned fields:** The `words` result field is exercised alongside an actual instruction pin.

**Low — Remaining regression coverage.** Add a remap that fails inside `parse_mapped` and assert the complete diagnostic prefix and original instruction location. Current sibling-binding tests exercise successful remaps and pinned-block rejection, leaving the corrected error path untested.

The reported 49 passing syntax tests and identical 414 words across 88 accepted declarations provide meaningful compatibility evidence. Matching rejection of the three unsupported opcodes is also encouraging.

Static review of the supplied packet. Workspace completion and independent execution remain unverified.
