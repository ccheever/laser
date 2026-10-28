import SPromote.RawChecked
import SPromote.Points

/-!
[inferred] Ordinary rows have no inserted transfer words. The checked target
row fixes both their exact main instruction and the next point, independently
of the Python proposal's call classification.
-- @ref LLP 0002.003#118-s4-the-route — derive one-word step geometry from the checked rewrite certificate.
-/
namespace SPromote.RewriteSound
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem noncall (row : Static.Row) (instruction : Arm64.Instr)
    (checked : TargetCheck.rowCheck row instruction = true) (notCall : row.call = false) :
    Target.callAt row.index = [] ∧ Target.point (row.index+1) = Target.point row.index+1 := by
  simp only [TargetCheck.rowCheck,Bool.and_eq_true] at checked
  have crossing := checked.1.1.1
  change (if row.call then _ else decide (Target.callAt row.index = [])) = true at crossing
  rw [notCall] at crossing
  have empty := of_decide_eq_true crossing
  refine ⟨empty,?_⟩
  have point := of_decide_eq_true checked.2
  simpa only [empty,List.length_nil,Nat.mul_zero,Nat.add_zero] using point

theorem main (row : Static.Row) (instruction : Arm64.Instr)
    (checked : TargetCheck.rowCheck row instruction = true) :
    Target.instructionAt (Target.point row.index+(Target.callAt row.index).length) =
      TargetCheck.relocated row.index (Target.point row.index+(Target.callAt row.index).length)
        (TargetCheck.expected instruction) := by
  simp only [TargetCheck.rowCheck,Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.1.2

#print axioms noncall
#print axioms main
end SPromote.RewriteSound
