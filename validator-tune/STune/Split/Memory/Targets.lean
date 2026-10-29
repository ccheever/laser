import STune.Split.Memory.TargetChecks

-- @ref LLP 0002.003#34-producers — expose ordinary target operands from the bounded kernel certificate.
namespace STune.Split.Memory.Targets
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem target (index : Nat) (bound : index < 6027)
    (notLink : ∀ load size rt rn mode, Certificate.source index = .memory load size rt rn mode → rt.toNat ≠ 30)
    (candidate : Instr) (member : candidate ∈ (Certificate.selected index).toList) : Metadata.targetForm candidate = true := by
  have raw := checked index bound
  unfold check at raw
  cases word : Certificate.source index <;> rw [word] at raw
  all_goals first | exact List.all_eq_true.mp raw candidate member | skip
  case memory load size rt rn mode =>
    change ((Certificate.selected index).isSome &&
      (if rt.toNat = 30 then true else (Certificate.selected index).toList.all Metadata.targetForm)) = true at raw
    simp only [Bool.and_eq_true] at raw
    have raw := raw.2
    rw [if_neg (notLink load size rt rn mode word)] at raw
    exact List.all_eq_true.mp raw candidate member

theorem retained (index : Nat) (bound : index < 6027) (load : Bool) (size : Size) (rt rn : Reg) (mode : Address)
    (source : Certificate.source index = .memory load size rt rn mode) :
    ∃ word, Certificate.selected index = some word := by
  have raw := checked index bound
  unfold check at raw
  rw [source] at raw
  change ((Certificate.selected index).isSome && _) = true at raw
  simp only [Bool.and_eq_true] at raw
  cases selected : Certificate.selected index with
  | none => simp only [selected,Option.isSome_none,Bool.false_eq_true] at raw; exact False.elim raw.1
  | some word => exact ⟨word,rfl⟩

#print axioms target
end STune.Split.Memory.Targets
