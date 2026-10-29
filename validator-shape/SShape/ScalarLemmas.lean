import SShape.Lookup

/-! [inferred] A wrap-aware interval identity for every 64-bit input.
The separate per-site checks cover the four byte classifiers. Universal
interpretation of their actual CFGs remains explicit row work.
-- @ref LLP 0002.003#34-producers — kernel-checked interval arithmetic.
-/
namespace SShape.ScalarLemmas
open Validator
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

theorem interval (x low high : BitVec 64) (ordered : low.ule high = true) :
    (low.ule x && x.ule high) = ((x-low).ule (high-low)) := by
  apply Bool.eq_iff_iff.mpr
  simp only [Bool.and_eq_true,BitVec.ule_eq_decide,decide_eq_true_eq] at *
  bv_omega

#print axioms interval
end SShape.ScalarLemmas
