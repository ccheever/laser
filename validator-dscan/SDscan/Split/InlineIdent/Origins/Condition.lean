import SDscan.Split.InlineIdent.Origins.CompareRefine
import SShape.Split.Values.Asm

/-! [inferred] Actual unsigned branch decisions justify abstract comparison refinement.
-- @ref LLP 0002.003#34-producers — branch predicates come from the pinned NZCV semantics.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_condition_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (cond : BitVec 4) (taken : Bool)
    (condition : Arm64.condition s.flags cond = taken) :
    OriginCoreHolds a host (originCondition cond taken facts) s := by
  cases found : facts.compare with
  | none => simpa [originCondition,found] using holds
  | some comparison =>
    obtain ⟨lhs,rhs,flags,leftHolds,rightHolds,leftRef,rightRef⟩ := holds.2.1 comparison found
    have actual : Arm64.condition (SShape.Split.Values.Asm.cmpFlags lhs rhs) cond = taken := by
      change Arm64.condition (Arm64.addWithCarry lhs (~~~rhs) true).2 cond = taken
      rw [←flags]
      exact condition
    by_cases code2 : cond.toNat = 2
    · have word : cond = 2 := BitVec.eq_of_toNat_eq code2
      have order : decide (rhs.toNat ≤ lhs.toNat) = taken := by simpa only [word,SShape.Split.Values.Asm.cond2] using actual
      cases taken with
      | false =>
        have numeric : ¬(rhs.toNat ≤ lhs.toNat) := of_decide_eq_false order
        have narrowed := origin_refine_le_core a host facts s holds comparison.left comparison.right
          comparison.leftFact comparison.rightFact lhs rhs true leftHolds rightHolds leftRef rightRef (by simp; omega)
        simpa [originCondition,found,code2] using narrowed
      | true =>
        have numeric : rhs.toNat ≤ lhs.toNat := of_decide_eq_true order
        have narrowed := origin_refine_le_core a host facts s holds comparison.right comparison.left
          comparison.rightFact comparison.leftFact rhs lhs false rightHolds leftHolds rightRef leftRef (by simp; omega)
        simpa [originCondition,found,code2] using narrowed
    by_cases code3 : cond.toNat = 3
    · have word : cond = 3 := BitVec.eq_of_toNat_eq code3
      have order : decide (lhs.toNat < rhs.toNat) = taken := by simpa only [word,SShape.Split.Values.Asm.cond3] using actual
      cases taken with
      | false =>
        have numeric : ¬(lhs.toNat < rhs.toNat) := of_decide_eq_false order
        have narrowed := origin_refine_le_core a host facts s holds comparison.right comparison.left
          comparison.rightFact comparison.leftFact rhs lhs false rightHolds leftHolds rightRef leftRef (by simp; omega)
        simpa [originCondition,found,code3] using narrowed
      | true =>
        have numeric : lhs.toNat < rhs.toNat := of_decide_eq_true order
        have narrowed := origin_refine_le_core a host facts s holds comparison.left comparison.right
          comparison.leftFact comparison.rightFact lhs rhs true leftHolds rightHolds leftRef rightRef (by simp; omega)
        simpa [originCondition,found,code3] using narrowed
    by_cases code8 : cond.toNat = 8
    · have word : cond = 8 := BitVec.eq_of_toNat_eq code8
      have order : decide (rhs.toNat < lhs.toNat) = taken := by simpa only [word,SShape.Split.Values.Asm.cond8] using actual
      cases taken with
      | false =>
        have numeric : ¬(rhs.toNat < lhs.toNat) := of_decide_eq_false order
        have narrowed := origin_refine_le_core a host facts s holds comparison.left comparison.right
          comparison.leftFact comparison.rightFact lhs rhs false leftHolds rightHolds leftRef rightRef (by simp; omega)
        simpa [originCondition,found,code8] using narrowed
      | true =>
        have numeric : rhs.toNat < lhs.toNat := of_decide_eq_true order
        have narrowed := origin_refine_le_core a host facts s holds comparison.right comparison.left
          comparison.rightFact comparison.leftFact rhs lhs true rightHolds leftHolds rightRef leftRef (by simp; omega)
        simpa [originCondition,found,code8] using narrowed
    by_cases code9 : cond.toNat = 9
    · have word : cond = 9 := BitVec.eq_of_toNat_eq code9
      have order : decide (lhs.toNat ≤ rhs.toNat) = taken := by simpa only [word,SShape.Split.Values.Asm.cond9] using actual
      cases taken with
      | false =>
        have numeric : ¬(lhs.toNat ≤ rhs.toNat) := of_decide_eq_false order
        have narrowed := origin_refine_le_core a host facts s holds comparison.right comparison.left
          comparison.rightFact comparison.leftFact rhs lhs true rightHolds leftHolds rightRef leftRef (by simp; omega)
        simpa [originCondition,found,code9] using narrowed
      | true =>
        have numeric : lhs.toNat ≤ rhs.toNat := of_decide_eq_true order
        have narrowed := origin_refine_le_core a host facts s holds comparison.left comparison.right
          comparison.leftFact comparison.rightFact lhs rhs false leftHolds rightHolds leftRef rightRef (by simp; omega)
        simpa [originCondition,found,code9] using narrowed
    · simpa [originCondition,found,code2,code3,code8,code9] using holds

#print axioms origin_condition_core
end SDscan.Split.InlineIdent
