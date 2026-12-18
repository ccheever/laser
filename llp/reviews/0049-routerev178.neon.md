# LLP 0049.017.010.003, Moving machine control flow — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/routerev178.txt, SHA-256 e2c89a3a5f70f304c8b5d163cca24b7380dbd1cd09e52fe7edde644079e5d913

**Abstraction challenge**
The revised checker (`Route`/`FlagsLink`/`MatchOps`) is a narrow, ad-hoc control-flow matcher rather than reusable instruction semantics. `Sync` tracks only `shared`, `hidden`, or one `zero r` Z-bit; `alternate` hardcodes a single `sub`/`subs32` pair; `quiet` permits only `mov`/`copy`/`store` under differing flags. Because `Atom` splits on syntactic `Mark` operands with a frozen register bank, minor operand or scheduling changes fail. Moreover, the RFC's two halves—caller step projection and control-flow transfer—share no common abstraction.

**Rust comparison challenge**
"Keeping the Rust controls" is currently unsubstantiated: the Willow trial was unexecuted, and the four-placement comparison is incomplete. More fundamentally, comparing hand-reordered assembly against Rust conflates microarchitectural placement with proof-transfer cost—LLVM performs these branch layouts automatically without a bespoke Lean relation.

**Material changes before keeping as a research library**
1. Replace hardcoded `alternate`/`quiet` rules with a general, proof-carrying step-equivalence interface.
2. Finish binding the checker to the placed program (not just unexecuted word lists).
3. Split the withdrawn caller-embedding experiment from the control-flow transfer RFC.

**Strongest alternative**
Prove each machine image against a shared abstract CFG/IR (or generate layouts via a verified block-ordering pass) instead of pairwise word-array simulation.

**Stopping criterion**
Stop if a third routine requires another ad-hoc `Sync` case or `alternate` rule, or if the four-placement comparison shows no clear gain over the Rust control.
