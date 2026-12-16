# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrydraft61.txt, SHA-256 d37a01d5b8cbc10cedd613e9d3122d08dbcd3747e282617d45249afa068050d5

Not ratifying either proposal.

**1. 0039 rebuilds the unexplained 0037 loss.** The exact block ran 35–38% slower and no cause was isolated. The untested suspect is lane-to-scalar traffic: six lanes unpacked, then scalar stores. 0039 returns eight words likewise, keeps the `after` XORs scalar, and defers authored stores "until a need is measured". That need is measured. First run the 0037 block with lanes returned versus paired stores and the difference folded in-block. The six-parameter limit forces `after` outside; one interleaved row base removes it.

**2. Across the loop K has observation, not control.** Safety holds: carry is scalar K, so lost placement costs only time. The Clang prototype had typed vectors, no branch and no scalar difference, so it tested none of the hazards raised. The `else` merge joins a vector with four scalars; expect inserts at 1,684 run boundaries. Make the back-edge inspection a build gate on linked disassembly. Better, have `valid` emit run lengths so each run is a counted, merge-free region with one bounds check.

**3. 0038's constraints are right; its evidence has a gap.** The lane-to-literal mapping sits in the unverified emitter, and a consistent swap cancels in vector-in/vector-out tests. Require each lane observed through memory or X with asymmetric data, derive operand classes from the proved write set, and gate little-endian.

**4. Best separating comparison.** Fix one schedule and layout (u32 rows, same validation and carry coverage, equal pass and visit counts) and realise it four ways in the engine: portable K, pinned K, matching Rust, handwritten whole-loop assembly.
- **Missing control:** assembly versus best K.
- **Algorithm and schedule:** matching Rust versus compact tuned Rust.
- **Placement:** link-order spread.

If that assembly cannot beat tuned Rust, control is not the deficit. Time the recorded run histogram (mean ≈8.5, not 3–4) and report instructions, loads and branch misses per visit.

K beats Rust where proof pays: a validated-graph witness deletes the per-visit checks safe Rust must keep on `incoming[a]`.
