import SShape.Split.Values.Checks.M0
import SShape.Split.Values.Checks.M1
import SShape.Split.Values.Checks.M2
import SShape.Split.Values.Checks.M3

-- @ref LLP 0002.003#34-producers — expose the checked live boundary of each finite CFG path.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal plans

 theorem macro_checked (number band : Nat) (nb : number < 4) (bb : band < 9) : macroStatic number band = true := by
  match number with
  | 0 => exact Checks.macro_0 ⟨band,bb⟩
  | 1 => exact Checks.macro_1 ⟨band,bb⟩
  | 2 => exact Checks.macro_2 ⟨band,bb⟩
  | 3 => exact Checks.macro_3 ⟨band,bb⟩
  | n+4 => omega

structure MacroFacts (number band : Nat) : Prop where
  valid : ValidPlan (plan number band)
  nonempty : (plan number band).isEmpty = false
  sourcePure : (instructions (plan number band)).all PureCases.eligible = true
  sourceLR : (instructions (plan number band)).all (SClean.RegisterPath.keeps 30) = true
  targetPure : (targetCode number).all PureCases.eligible = true
  targetReserved : (targetCode number).all shapeReserved = true
  targetLR : (targetCode number).all (SClean.RegisterPath.keeps 30) = true
  targetInternal : (targetCode number).all STune.Checker.internal = true
  length : Certificate.point (macroStart number)+(targetCode number).length = Certificate.point (macroStop number)
  projection : (plan number band).flatMap (fun item => Certificate.emitted item.1) = targetCode number
  input : (macroSrc number).val ∈ ordinaryLive (macroStart number)
  output : ∀ q ∈ ordinaryLive (macroStop number), q < 31 ∧
    (q = (macroDst number).val ∨ (q ∈ ordinaryLive (macroStart number) ∧
      (instructions (plan number band)).all (SClean.RegisterPath.keeps q) = true ∧
      (targetCode number).all (SClean.RegisterPath.keeps q) = true))
  boundary : boundary (macroStop number) = true
  stopBound : macroStop number < 4419

 theorem macro_facts (number band : Nat) (nb : number < 4) (bb : band < 9) : MacroFacts number band := by
  have checked := macro_checked number band nb bb
  simp only [macroStatic,Bool.and_eq_true,decide_eq_true_eq] at checked
  rcases checked with ⟨⟨⟨⟨⟨⟨⟨⟨⟨⟨⟨⟨sourceCheck,nonempty⟩,sp⟩,slr⟩,tp⟩,tr⟩,tlr⟩,ti⟩,length⟩,projection⟩,input⟩,output⟩,boundary⟩
  refine ⟨?_,nonempty,sp,slr,tp,tr,tlr,ti,length,projection,input,?_,boundary.1,boundary.2⟩
  · intro index instruction member
    have site := List.all_eq_true.mp sourceCheck (index,instruction) member
    have site := of_decide_eq_true site
    have info := info_checked ⟨number,nb⟩
    have stopEq : (Certificate.proposal.macros[number]?.getD default).stop = macroStop number := info.2.1
    rw [stopEq] at site
    exact ⟨by have stop := boundary.2; omega,site.2.2⟩
  · intro q member
    have site := List.all_eq_true.mp output q member
    simp only [Bool.and_eq_true,decide_eq_true_eq] at site
    by_cases same : q = (macroDst number).val
    · exact ⟨site.1,Or.inl same⟩
    · simp only [same,↓reduceIte,Bool.and_eq_true,decide_eq_true_eq] at site
      exact ⟨site.1,Or.inr ⟨site.2.1.1,site.2.1.2,site.2.2⟩⟩

end SShape.Split.Values
