# LLP 0050.001.008, One contract through linking — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/evidence184.txt, SHA-256 c02b8f7a17ad076cc5adb3b00e8bb8b4d34e3e98dd0ac3c4e18c29c4fc01e687

**Verdict:** Earlier objections are resolved. No design blocker remains to keeping this as a private-only experiment, contingent on the pending fresh end-to-end run reproducing the development replay.

**Objections resolved:**
- *Unchecked arms:* `comptime if` (max 3, non-nested, placed entry, inspection-only) assembles and checks all $2^k$ variants, rejecting deferred scalar obligations on hypothetical paths and misspelled `else:` labels.
- *Relocation & nonzero columns:* `Embed.liftRun` checks decoded instructions and shifted branch targets at every index (excluding `adr`/indirect branches); `Entrance.enter`/`padded` prove execution from word 0. `Field.ofLane` and `Physical.preserveColumn` cover nonzero columns and partial failures.
- *Alignment:* The `NOP` control and descriptive cross-layout rule prevent attributing alignment shifts to one instruction.

**Rust comparison & faster K:**
- *Rust challenge:* Separately compiled `extern "C"` controls (`record_control.o`) pay ABI overhead that integrated Rust avoids; the integrated Rust gap stays open, and `execute`'s `match` dispatch can perturb branch prediction across arms.
- *Faster K (same guarantees):* In the 2-step loop, replacing the entry `add` and two post-indexed `str`s with offset stores (`[pcs,#off]`, `[pcs,#(off+stride)]`) plus one `add pcs,pcs,#(2*stride)` eliminates the prefix and halves loop-carried address dependencies without weakening `Field` or `preserveColumn`.
