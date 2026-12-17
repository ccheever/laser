# LLP 0047.010.003, Register placements — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/decision105.txt, SHA-256 694b80333f284d73a0898596ddca09826f99c823279e9a28c495b24a148ee9e7

**Final assessment, not a ratification**

**Decision.** Keep/Revise/Withdraw fits the evidence, but "last definition by name" is narrower than it reads.
- Coverage is opt-in. `solve` names four registers, while v2/v3, v16/v17 and x13/x14 cross back edges raw. They still get only the defined-on-every-path check the RFC set out to replace, and NZCV has no cell.
- The carry is dead across `handler`: `normals` reads it last and `commit` rewrites it. Ibex3 therefore tests survival only across the row latch. By my reading `lower = v22` should be accepted, and that positive reuse case is missing.

**Rust comparisons.**
- `live_original` at 0.78 is not a solver result. The control runs through a hook, makes 193/139 more allocations, and has no `rows_original`.
- Matched Rust (0.95 rows) is a transliteration. Against tuned Rust, K loses: 1.32–1.34 rows, 1.03–1.05 live.
- Rows and live deltas imply incompatible solver shares, roughly 15% via tuned and 29% via matched. Resolve that before attributing anything.

**Beating Rust, same guarantees.** Register numbers won't do it (0.993–1.003).
- Port tuned's strategy: suppress unchanged stores and split pass one.
- Take width as a checked bind so narrow functions drop `upper`.
- Extend the store-order proof to each suppressed store.
- The solver is a minority of `live`, so also emit RegSet layout directly.

**Test-only risks.**
- The 14.23 s vs 7.21 s cost is unpaired. The model is inlined per certificate, so re-elaboration may dominate.
- Lean rejections in this packet cover only the 15-word decoder.
- `scalar()` and `scalarOperands` can drift with no production consumer.

**Next experiment.** Outline `handler` behind a real `bl`, with x8/x10 crossing it and v16/v17 returned. Require:
- x30 as a tracked cell (currently outside the bank);
- clobbers recovered from callee words;
- swapped v16/v17 destinations rejected by placement before differential replay.

Withdraw if it needs trusted clobber declarations.
