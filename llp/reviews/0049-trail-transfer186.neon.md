# LLP 0046.048 and 0049.017.010.003, Trail and store steps — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/transfer186.txt, SHA-256 5df79f7ab7bb20c683d25829d125cfc15fd8389d0edd6af2c0b0ea35d2832238

**Recommendations**
- **Keep:** Qualification closed; zero streak/adoption credit; ABI/memory contract checks (4,608 visits, dirty-upper probes, linked-word hashes).
- **Revise:** Next milestone to require ordinary selection of backward-branch loops with user invariants, decreasing measures, and end-to-end writer-to-consumer Lean proofs.
- **Withdraw:** Any performance claim from `adjust` (3/48 duplicate-check failures make timings descriptive only) and any inference that `words.py` proves usability.

**Objections & Comparison**
K, Rust, and Arm64 are not apples-to-apples: Rust legally elides cancelled-pair writes (the contract allows original bits or last append) and processes 4 IDs; `gold`/`adjust` preserve every append; portable K is scalar. Repeating `irregular` warms branch predictors. Linked-word checks and tests cannot establish universal soundness or loop termination.

**Frozen Author Verdict**
No. A frozen K author can only approximate `gold` post-disclosure via awkward workarounds (`tbl`, register `lsr`) and `words.py`; ordinary builds reject `nzcv`, backward branches, `movi`, and immediate `lsr`, and `adjust` lacks a Lean proof.

**Strongest Next Investment & Speedup**
Invest in ordinary selection and Lean verification of structured loops (flags, permissions, prefix transfer) before opcode expansion. With identical guarantees, go faster by adding `movi`/`and` (replacing `tbl` in `fare`) and 4-wide `ldp`/`stp` unrolling in `feed`'s proven-capacity fast path.
