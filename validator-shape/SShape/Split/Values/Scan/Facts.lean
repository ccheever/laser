import SShape.Split.Values.Scan.Static

-- @ref LLP 0002.003#34-producers — expose the checked scan interface without reducing the image in the generic induction.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] Certificate.source Certificate.point

structure Facts (mode : Nat) : Prop where
  valid : ValidPlan (sourcePlan mode)
  nonempty : (sourcePlan mode).isEmpty = false
  sourceRO : (instructions (sourcePlan mode)).all readOnly = true
  sourceLR : (instructions (sourcePlan mode)).all (SClean.RegisterPath.keeps 30) = true
  targetRO : (instructions (targetPlan mode)).all readOnly = true
  targetReserved : (instructions (targetPlan mode)).all shapeReserved = true
  targetLR : (instructions (targetPlan mode)).all (SClean.RegisterPath.keeps 30) = true
  projection : (sourcePlan mode).flatMap (fun item => Certificate.emitted item.1) = instructions (targetPlan mode)
  output : ∀ q ∈ ordinaryLive (stopIndex mode), q < 31 ∧
    (q = 13 ∨ (q ∈ ordinaryLive 76 ∧
      (instructions (sourcePlan mode)).all (SClean.RegisterPath.keeps q) = true ∧
      (instructions (targetPlan mode)).all (SClean.RegisterPath.keeps q) = true))
  boundary : boundary (stopIndex mode) = true
  bound : stopIndex mode < 4419

 theorem facts (mode : Nat) (bound : mode < 3) : Facts mode := by
  have checked := static_checked ⟨mode,bound⟩
  simp only [static,Bool.and_eq_true,decide_eq_true_eq] at checked
  rcases checked with ⟨⟨⟨⟨⟨⟨⟨⟨⟨valid,nonempty⟩,sr⟩,slr⟩,tr⟩,reserved⟩,tlr⟩,projection⟩,output⟩,boundary⟩
  refine ⟨?_,nonempty,sr,slr,tr,reserved,tlr,projection,?_,boundary.1,boundary.2⟩
  · intro index instruction member
    exact of_decide_eq_true (List.all_eq_true.mp valid (index,instruction) member)
  · intro q member
    have checked := List.all_eq_true.mp output q member
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    by_cases same : q = 13
    · exact ⟨checked.1,Or.inl same⟩
    · simp only [same,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at checked
      exact ⟨checked.1,Or.inr ⟨checked.2.1.1,checked.2.1.2,checked.2.2⟩⟩

 theorem input13 : 13 ∈ ordinaryLive 76 := by decide +kernel
 theorem input9 : 9 ∈ ordinaryLive 76 := by decide +kernel
 theorem point76 : Certificate.point 76 = 76 := by decide +kernel
 theorem point91 : Certificate.point 91 = 84 := by decide +kernel
 theorem mapped_stop (mode : Nat) (bound : mode < 3) :
    Certificate.point (stopIndex mode) = if mode = 2 then 76 else 84 := by
  match mode with
  | 0 => exact point91
  | 1 => exact point91
  | 2 => exact point76
  | m+3 => omega

end SShape.Split.Values.Scan
