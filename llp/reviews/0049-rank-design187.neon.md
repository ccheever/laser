# LLP 0049.017.010.003, A ranked rule at loop headers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/design187.txt, SHA-256 e402dd237b89a463d6362c6b002705182d153270f2ad93d37d4ce837c854dd66

**Design & Alternatives.** A ranked header rule over `Path.wp` is the right first step, but a `Nat` measure forces brittle packing for nested loops; use a `WellFounded` relation instead. Also, `Path.wp` appends `acc ++ w` per step; use reverse-cons or difference lists to avoid quadratic proof terms.

**Unsoundness Risks.** `Edit.change` only checks `p = e.output`, leaving `e.output+4` exposed on 64-bit `wideResult` routines unless `storeAt` and `SlotFor 8` are unified. Keeping theorems private is vital: any hand-written postcondition or mismatched `wideResult`/frame flag weakens the contract. Finally, `wp` ignores code/data aliasing; compiler obligations must enforce `Placed`-style disjointness.

**Test Criteria & Selection.** Willow and `fare` are insufficient—neither tests read-after-write hazards or multi-header loops. Require `feed` plus a negative overlapping-write test. Ordinary selection should lift `entry.rs`’s `nzcv` and backward-branch bans *only* when paired with a compiler-generated obligation binding linked words, ABI width, and portable equivalence.

**Rival Evidence & Speedups.** Rust/Arm64 ratios conflate algorithm, host-specific `FEAT_CSSC`, and warm predictor learning; Rust’s pair-cancellation also violates strict edit-log equivalence. To run faster safely: NEON-vectorize read-only `fare`; in `feed`, cache the top element in a register and hoist capacity checks to preserve exact write logs—or relax the contract to final-memory equivalence plus confinement.
