# LLP 0049.017.013, Checking callers — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design assessment re-review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/positions237.txt, SHA-256 eb4dcbb16346c9dcb7db581e595f4577e83a683208d3e4d6d96aa18b6952588b

**Draft assessment, no ratification; packet only.**

**Blocker:** none found. The shuffle is now unbiased (threshold 2^64 mod n), position balance is exact and enforced, and every 4,096 figure matches the output for layouts 0/1. Keep/Revise/Withdraw follow from the data.

**Prose corrections**
- `main` runs the 552-case check for lift, repair and thin only; "per source" overstates Early and bottom-tested coverage.
- Short-mix, 257, 1,048,576 rows and placement-1 refusals are absent from this packet; unverified here.

**Rust comparison**
- `inner` matches `calls` in size and frame: one control, not two.
- Tuned Repair Rust stayed branchy scalar; 1.34 is likely misprediction-masked. Dense 2.93 is the cleaner gap. Add a branchless select arm.
- Dense K/calls is 1.000, cluster 1.088: the "unresolved" gap appears to sit in K's skip path.

**Beating Rust**
Strict-call Lift likely sits at the taken-branch floor; expect ties. Under the value contract, inline leaves via the existing leaf proof, then emit checked NEON Lift and branchless Repair (LLVM left Repair scalar), judged against that select arm.
