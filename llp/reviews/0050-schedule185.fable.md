# LLP 0050.001.008, One contract through linking — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/schedule185.txt, SHA-256 4ec3ff1bc98a7eaaeab898a35b961e6be78c8b7a7f59aaf27a8d0813438b7551

**Verdict: no blockers for a private trial on this evidence.** One open gate: only run0 `Plans` is shown, so run1 must pass before its samples count.

- **Proof reuse:** sound, not free. `storeAt` is a new statement-level rule. Also count the write→output case, the dual narrow continuation, `Away` threading and the wide leaf.
- **Edits vs publication:** closed. `SlotFor 8` over the identical log excludes base and base+4.
- **Witnesses:** direct and two-edge paths bind the actual BL, B and body words, with wrong-target and B-for-BL refusals.
- **Initializations:** restore, poison, guard rows and prefill suffice.
- **Matched Rust:** opcode presence only, not structure.

**Comparison challenges**
- Rust `pair` already uses offset stores on middle/last, so only `offset`/`straight` match it there.
- Links vary K phase but not Rust-control placement.
- `k2` shares `k`'s call site and body, so the floor omits placement noise.
- Five-process bootstrap intervals are descriptive only.

**Faster K** (same contract, new certificate)
- Emit `b.hs success` for the first copy's `b.lo`/`b` pair.
- Use one 64-bit `next=pc+width` compare for both reject and success, dropping `sub remain`, the second `cmp` and `final`.
- The load-load-add chain bounds any gain.

**Next:** yes, freeze both, tactics included, after run1.

**Future work:** `wrong_offsets` beyond `middle`, the reverse direction, loader/ABI/host assumptions.
