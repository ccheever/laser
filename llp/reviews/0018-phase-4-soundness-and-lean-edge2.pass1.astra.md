**The direction is right, but the proof architecture needs revision before the proposed exit gates are credible.** This review uses the supplied documents; the sandbox prevented local inspection, so I have not independently confirmed the reported bugs.

1. **The theorem does not yet close the interprocedural contract boundary.**

   `checkFn_sound` assumes the function’s own `requires`, but the proposed per-function input does not establish which callees, contracts, implementations, or mutation effects its calls refer to. Proving a callee’s precondition is only part of the obligation: the checker must also justify whatever facts survive or become available after the call. Runtime precondition guards preserve safety on failed preconditions, but introduce a possible trap that a caller’s `no_trap` claim must account for.

   This is fundamental because the private-function contract hole identified by the audit crosses exactly this boundary. Independently checking functions against unvalidated call assumptions can recreate it.

   **Instead:** define a module-level soundness theorem over a bound function environment, with explicit call effects and validated contracts. Start with acyclic calls if necessary. Also distinguish check-deletion safety, postconditions on normal return, and termination: the stated theorem proves neither termination nor the promised `decreases` property. Either add that guarantee explicitly or identify it as outside the mechanized claim.

2. **Plain Farkas certificates are not a sufficient universal proof vocabulary as specified.**

   Farkas combinations justify linear consequences. The promised coverage also includes integer strengthening, variable multiplication, division/remainder, and exact modular operations. Integer reasoning can require rounding—for example, deriving `x ≤ 0` from `2x ≤ 1` for integer `x`—while multiplication needs sound semantic bounds or other specialized rules. These do not all follow from a positive-integer weighted sum of hypotheses.

   This is fundamental because the RFC makes complete corpus coverage depend on every obligation fitting this certificate scheme. The proposed wrapping promotion lemmas already acknowledge the need for additional semantic proof rules.

   **Instead:** make Farkas one rule in a small, explicitly specified certificate language. Include proved rules for integer strengthening, interval arithmetic, machine operations, and conservative abstraction. Demonstrate certificate production for representative existing deletions before committing to `158/158` preservation. Unsupported proofs must retain checks or produce residuals.

3. **The sequence freezes the witness producer before establishing the checker’s semantics and feasibility.**

   Step 4.1 requires complete witnesses and a standalone Rust checker before Step 4.2 establishes the formal semantics. Meanwhile, Step 4.2 spans loops, calls, mutable containers, machine arithmetic, postconditions, native execution, and kernel replay. A Rust round-trip checker cannot establish that this representation captures the obligations the eventual soundness theorem needs.

   This is structural: the mathematical checker should determine what constitutes sufficient evidence. Designing the full producer first risks encoding the current verifier’s assumptions into the new boundary.

   **Instead:** retain an independent soundness-hotfix milestone, then build one narrow vertical slice: a wrapping-counter loop over a slice, a deleted bounds check, a call contract, and an executable soundness theorem. Extend semantics, witnesses, and corpus coverage together. Treat the build-time and replay-latency numbers as benchmark targets until this slice supplies measurements.

On the four forks:

- **Fork 1 — Whole-function versus VC-only:** Choose the whole-function checker as the destination. VC-only checking is a useful intermediate milestone, but leaves Rust VC generation in the TCB. Lean must independently determine obligation coverage and validate control-flow and call assumptions.

- **Fork 2 — Native versus kernel replay:** Support both, initially on the vertical slice. Use the compiled checker for routine work and kernel replay for stronger assurance. The latter must check the actual serialized program and witness; `native_decide` does not provide the advertised escape from native-code trust. Keep the two assurance claims distinct.

- **Fork 3 — Sequencing:** Soundness closure first, then the mechanized vertical slice, then coverage expansion. Sync `ibex3` after the fixes to exercise the repaired compiler against product code. Deferring SMT is reasonable given the stated absence of blocked workloads; local solver installation status should not determine the architecture.

- **Fork 4 — Wrapping arithmetic:** The proposed approach is sound in principle: exact modular semantics, conditional promotion to mathematical arithmetic, otherwise type-range abstraction. Generalize promotion to proving `MIN_T ≤ a ± b ≤ MAX_T`, including signed operations. For loop progress, prove no-wrap wherever progress depends on it; range abstraction alone cannot establish strict decrease.

**Verdict: Needs revision. Confidence: 90/100.**