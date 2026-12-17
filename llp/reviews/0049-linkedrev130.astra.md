# LLP 0049.012.009, Linked iterations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/linkedrev130.txt, SHA-256 79a2614fd0342a4a048b42084f48aefea6934efd3401b6f7dd76d4db9cfbb789

**The proposed vertex check has a counterexample.** In `_partial_value_tally`, replace `0x1b4–0x1b8` with `cmp w10,#32; b.eq 0x1d8`. Every packet survives. With 12 rows, the second group skips the partial reduction and enters cleanup with a pointer in `x9`. The equality can be false at every vertex of the proposed triangle yet true inside it. Vertex extrema justify affine inequalities. Disequality requires excluding zero across the entire integer domain. Split ambiguous paths or reject them. Prove absence of wrap before lifting bit-vector comparisons into integer arithmetic.

**Lean replay still needs a soundness theorem.** Kernel reduction establishes that the checker accepted these words. Prove that acceptance implies terminating execution under a small-step Arm64 subset semantics, with ordered reads, exact return pair and preserved ABI state. Compose that theorem with `Fold.folded`. `Fold.malformed` alone establishes neither status four nor absence of reads. Keep extraction, ISA fidelity, memory validity and actual caller binding explicit assumptions.

**Author control remains incomplete.** A recurrence can algebraically cancel a dependency on another lane while retaining the requested token equation. Offer a separate demand for independent physical dependency chains and a cycle budget. Check operand dependencies before algebraic simplification.

**Rust remains ahead.** Eight-way K trails matched Rust by 1.1–1.3% overall and 13.8–14.8% on short vectors. The shipping comparison establishes no emitter gain. Randomize both layouts and give tuned Rust identical optimization opportunities.

Try immediate-offset paired loads, one proved group countdown and a short-vector path. Preserve logical guards, failure order and ownership. Measure paired uncertainty, code size, memory and actual integrated workloads before adoption.
