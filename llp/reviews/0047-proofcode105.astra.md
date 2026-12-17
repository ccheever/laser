# LLP 0047.010.003, Register placements — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/proofcode105.txt, SHA-256 f77a5849d62467cb6eb37bf278306690c187e2eedb5938c590a06f7c109f0855

**No demonstrated blocking fault in the stated scope.** The backward requirements and Lean induction agree on entry, joins, backedges, read-before-write and returns. Ordered scalar operands close the dependency-mask ambiguity. Retaining `vectorImage`, `Checked` and the typed ABI comparison is appropriate under the stated trust assumptions.

**One unresolved parser boundary.** `Places::operand` silently ignores noncanonical raw register spellings. Try `eor x.carry, x02, x.word` with `carry = x2`. If the original parser accepts `x02`, the named destination also labels the raw source, defeating the mixed-name prohibition. The packet omits that parser, so this is a targeted regression test, not an established counterexample.

**Evidence gap.** The solver names scalar state but leaves `passNumber` and `rowIndex` at their original physical locations. The XOR assertions establish vector relocation only. The RFC’s scalar solver reassignment remains un demonstrated.

**Rust comparison.** Assuming K/Rust ratios, shipping Rust loses roughly 1–2% on live and 4–5% on rows. Optimized Rust reverses that result decisively. The old-placement comparisons provide no convincing placement speedup. Establish equivalent validation, ownership, fuel and failure behavior for each optimized arm before interpreting the gaps.

For a separate optimization experiment, certify contiguous runs with fallthrough successors and empty handler ranges. Skip repeated graph loads and dispatch within proven runs while retaining the general path for self-edges and exceptional rows. Charge classification and storage to full-call measurements and give optimized Rust the same opportunity.

No ratification.
