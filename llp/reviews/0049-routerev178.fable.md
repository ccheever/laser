# LLP 0049.017.010.003, Moving machine control flow — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/routerev178.txt, SHA-256 e2c89a3a5f70f304c8b5d163cca24b7380dbd1cd09e52fe7edde644079e5d913

**Independent re-review of the route relation — no approval implied; based only on the supplied evidence, nothing run.**

**Abstraction.** `Route.check` is not a general control-flow relation. It accepts the same ordered data operations under a different layout of pure W-compare control, plus one directional rewrite (`sub`→`subs`). Atoms are uninterpreted, so the mutant result is weak: `b.hs` and `b.hi` can never unify. A correct `cmp len,#1; b.lo` replacing `cbz len` would be refused the same way, so a refusal cannot separate wrong from unprovable.

**Rust comparison.** The four placements share every data instruction; only branch layout varies. Rust controls measure LLVM's placement, register allocation and bounds checks, so they cannot attribute a delta to the edit. The valid control is the original image under randomized link offset and alignment, with the exit mix stated.

**Changes before keeping.**
1. Add equivalent-but-refused controls and same-atom mutants (swapped successors, a store skipped on one path), and report the refusal rate.
2. Prove the checked word list is the placed image's bytes.
3. Require independent-decoder agreement for target-only opcodes (`subs` and `b.eq` in walk), which the source certificate never exercised.
4. Show `clear` has a source certificate: `transfer` appears only for `PCs`, and both queries report `proved=false`.
5. Document the direction: there is no `subs`→`sub`, so variants do not round-trip.

**Strongest alternative.** Prove the certificate once against a layout-free guarded graph of data operations and atom decision trees. Each image then discharges a one-sided refinement, with no privileged original.

**Stopping criterion.** Stop at the first fresh layout that needs a new `alternate` rule or atom, or if no placement beats the original outside randomized-layout noise.
