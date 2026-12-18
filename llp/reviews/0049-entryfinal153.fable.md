# LLP 0049.019.001, Public machine procedures — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/entryfinal153.txt, SHA-256 406d455c14c0ebbaa6157f4467f0486c059998569174d12c9a97e6dba9900887

**Verdict: keep as an experimental opt-in, but do not mark it closed until the workspace suite passes.**

**Proof: closes within the stated model.** All three word lists match the linked disassembly (hand-decoded). The frozen replay reproduces the author's proof hashes, and the moved-register deposit and mix passed without compiler edits. I found no hole in `decode`/`machine`.

**Execution: closes for the stated cases.** 864/2592 cases cover dirty high bits, sentinels and in-process bytes.

**Gaps (non-blocking):**
- The RFC says "reject fallthrough", yet accepted entries fall through labels (`update`→`finish`). Fix the wording.
- Ten rejections share one `decide` diagnostic, so none shows its intended rule fired. `wrong_authored` only swaps lists of different lengths.
- There are no negatives for X-width test/store, flag writes, backward branches or dead rows.
- Revised proof hashes differ from frozen ones; attach the model diff.

**Rust comparison: revise.** Keep functional parity. On timing, authored entries ran 1.13–2.79× matched Rust despite isomorphic instructions, and Rust itself swings from 0.72 to 1.52 ns. That suggests a caller, layout or memory-dependence artifact. Mode 3 is inlined, not boundary-matched. Report the gap as unattributed and add an A/A control.

**Next transfer test:** an independent author on the unedited compiler writes a leaf with two overlapping immutable views plus an edit, a mid-signature scalar and the result address in x7. It should use `sub`/`and`/`orr`, immediates and a nonzero literal.
