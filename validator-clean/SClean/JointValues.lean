import SClean.JointRows

/-!
[inferred] Equality of checked symbolic names yields actual register equality
when both independently checked demands contain that register.
-- @ref LLP 0002.003#34-producers — derive real operands from two-sided live interpretations.
-/
namespace SClean.JointValues
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem location (sourceLive targetLive : List Nat) (values : Symbolic.Pair) (environment : Environment) (frame : Addr)
    (source target : Arm64.State) (related : JointRows.Related sourceLive targetLive values environment frame source target)
    (q : Nat) (sourceMember : q ∈ sourceLive) (targetMember : q ∈ targetLive) (allowed : valid q = true)
    (checked : Symbolic.same (values.source q) (values.target q) = true) : view frame source q = view frame target q := by
  have same : values.source q = values.target q := of_decide_eq_true checked
  rw [←related.1 q (Or.inl sourceMember) allowed,←related.2 q (Or.inl targetMember) allowed,same]

theorem register (sourceLive targetLive : List Nat) (values : Symbolic.Pair) (environment : Environment) (frame : Addr)
    (source target : Arm64.State) (related : JointRows.Related sourceLive targetLive values environment frame source target)
    (r : Fin 31) (sourceMember : r.val ∈ sourceLive) (targetMember : r.val ∈ targetLive)
    (checked : Symbolic.same (values.source r.val) (values.target r.val) = true) : source.x r = target.x r := by
  apply ValueInterpretation.register frame source target r
  exact location sourceLive targetLive values environment frame source target related r.val sourceMember targetMember
    (by simp [valid,SPromote.WordView.valid,r.isLt]) checked

#print axioms register
end SClean.JointValues
