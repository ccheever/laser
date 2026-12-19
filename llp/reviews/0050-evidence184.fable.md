# LLP 0050.001.008, One contract through linking — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/evidence184.txt, SHA-256 c02b8f7a17ad076cc5adb3b00e8bb8b4d34e3e98dd0ac3c4e18c29c4fc01e687

**Verdict:** no blocker to keeping this as a private experiment. The earlier objections are resolved: every expansion is assembled, decoded and frame-checked, a missing or misspelled else is unambiguous, `liftRun` consults the decoder at both positions, nonzero columns have proofs and probes, and the NOP control exists.

**Fix before the fresh run counts as evidence**
- **One positive link only:** the log's second block is the bypass image. Dense's `0x17fffe17` at `0x100046f04` lands on `0x100046760` (the tagged body), and middle's lands on target+4. Positive run 1, `alignedCall`, the `boundCall` axioms and the runtime pass line are absent.
- **Layout arms:** they are filtered by a mnemonic deny-list that leaves `tbz`, `blr` and `adrp` unnamed. Use decoded edges instead.
- **Encoder cross-check:** it is silently skipped whenever choices exist.

**Rust comparison**
- **Call path:** K pays BL→`b`→body, while the Rust controls are called directly.
- **Alignment:** only K's varies between links; `record_control.o` placement is uncontrolled.
- **Like-for-like:** only `pair` matches K's schedule and ABI. Its pinned `0x9ac96d09` looks like CSSC `umin`, so it is host-specific.

**Faster K, same guarantees**
The load→load→add recurrence bounds both languages, and the ADD runs once per call. Two candidates, each a separate schedule experiment:
- A direct BL to the body.
- Fusing the per-step exit branches under `Certifies`.
