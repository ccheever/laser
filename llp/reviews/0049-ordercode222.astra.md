# LLP 0049.017.010.002, Physical order of continuations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/ordercode222.txt, SHA-256 c1379b1deb530e1125821b57b96e0910d95e980bb664991827da194eb113e91d

**No high- or medium-severity correctness defect found in the supplied extension.** Two low-severity regression gaps remain. This is a packet-only review, without ratification.

### Findings

- **Low — Lean bounds regression is inconclusive.** `machine [.jump 1] [] 1 0 [] 0 none` exhausts fuel before looking up the destination. It would still reject if destination lookup incorrectly wrapped. Add a two-word example jumping past the end with fuel remaining, initialized status and output, and a successful control jumping to the final return.
- **Low — inspection boundary lacks a targeted regression.** The inspector now obtains successful scalar encoding for some backward-edge bodies previously declined. Exercise the same acyclic backward helper exit through ordinary selection, inspection including layout alternatives, and explicit scalar refinement. Require identical words where supported and the existing forward-edge refusal for refinement. Include a genuine cycle that remains inspection-only.

### Correctness assessment

Signed imm19 and imm26 decoding agrees with the masked encoder. The subtraction guard prevents natural-number underflow, and fixed opcode checks exclude wider tests and linked branches.

The active-path walk distinguishes cycles from completed joins, preserves taken-first ordering, and charges parallel edges and repeated suffixes independently. The 1,024/1,025 boundary fixture is correctly counted. Code-length fuel remains sufficient for every acyclic path. Reverse freshness analysis retains distinct escape edges and checks every predecessor for bypasses and register overwrites.

The 256-word and 1,024-step limits remain frontend obligations. Lean independently enforces successful bounded replay, authored operands and guarded trace equality.

### Rust comparison and improvements

The strongest forward control is **11 words**, beating both 12-word layouts on raw size. All five occupy 64 bytes when rounded to 32-byte alignment. Report actual linked spacing and paired uncertainty before attributing a timing difference to branch direction.

Add optimized Rust spelling that loads `first` before testing destination length, matching K’s source order. Inspect both optimization levels for generated-code differences. Shipping performance remains unassessed.

For K, schedule the guarded destination load before the independent XOR to overlap load latency. In `combine`, replace the copy-plus-add with `add w11,w8,w2`. Preserve the final reload for exact trace equality. Reprove and measure both changes independently.
