import SDscan.Split.Quote.Code

/-! [inferred] Extend the existing scalar reserved-register checker only for
the vector forms used by the quote block. Every accepted form is justified
against Arm64.exec; no operand-only audit is substituted for the semantics.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve full v8–v15 at every prefix.
-/
namespace SDscan.Split.Quote
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

 def vectorReserved (instruction : Arm64.Instr) : Bool := match instruction with
  | .memory true .q d _ (.offset _)
  | .vecMovi d .. | .vecCompare _ d .. | .vecLogical _ d .. | .vecShrn d .. =>
    decide (d.toNat < 8 ∨ 15 < d.toNat)
  | .vecToGP _ _ d _ _ => decide (d.toNat ≠ 6 ∧ d.toNat ≠ 18 ∧ d.toNat ≠ 29)
  | _ => false

 theorem vectorReserved_sound (instruction : Arm64.Instr) (checked : vectorReserved instruction = true) :
    ReservedInstruction instruction := by
  cases instruction <;> simp only [vectorReserved] at checked
  all_goals try contradiction
  case memory load size d n mode =>
    cases load <;> cases size <;> cases mode <;> simp only [vectorReserved] at checked
    all_goals try contradiction
    all_goals
      have outside := of_decide_eq_true checked
      intro s
      refine ⟨rfl,rfl,rfl,rfl,?_⟩
      intro r lo hi
      change (if r.val = d.toNat then _ else s.v r) = s.v r
      have ne : r.val ≠ d.toNat := by omega
      simp only [ne,ite_false]
  case vecMovi d imm small =>
    have outside := of_decide_eq_true checked
    intro s
    refine ⟨rfl,rfl,rfl,rfl,?_⟩
    intro r lo hi
    change (if r.val = d.toNat then _ else s.v r) = s.v r
    have ne : r.val ≠ d.toNat := by omega
    simp only [ne,ite_false]
  case vecCompare op d n m =>
    have outside := of_decide_eq_true checked
    intro s
    refine ⟨rfl,rfl,rfl,rfl,?_⟩
    intro r lo hi
    change (if r.val = d.toNat then _ else s.v r) = s.v r
    have ne : r.val ≠ d.toNat := by omega
    simp only [ne,ite_false]
  case vecLogical op d n m =>
    have outside := of_decide_eq_true checked
    intro s
    refine ⟨rfl,rfl,rfl,rfl,?_⟩
    intro r lo hi
    change (if r.val = d.toNat then _ else s.v r) = s.v r
    have ne : r.val ≠ d.toNat := by omega
    simp only [ne,ite_false]
  case vecShrn d n amount =>
    have outside := of_decide_eq_true checked
    intro s
    refine ⟨rfl,rfl,rfl,rfl,?_⟩
    intro r lo hi
    change (if r.val = d.toNat then _ else s.v r) = s.v r
    have ne : r.val ≠ d.toNat := by omega
    simp only [ne,ite_false]
  case vecToGP width bits d n index =>
    obtain ⟨six,eighteen,twentyNine⟩ := of_decide_eq_true checked
    intro s
    simp only [Lower.exec_toGP,Arm64.State.write,Arm64.State.writeX]
    split <;> simp_all [show (6 : Fin 31).val = 6 from rfl,
      show (18 : Fin 31).val = 18 from rfl,show (29 : Fin 31).val = 29 from rfl]

    all_goals omega

 def reservedCheck (instruction : Arm64.Instr) : Bool :=
  SShape.shapeReserved instruction || vectorReserved instruction

 theorem reservedCheck_sound (instruction : Arm64.Instr) (checked : reservedCheck instruction = true) :
    ReservedInstruction instruction := by
  rcases Bool.or_eq_true_iff.mp checked with scalar | vector
  · exact SShape.shapeReserved_sound instruction scalar
  · exact vectorReserved_sound instruction vector

 theorem vector_reserved_checked : (List.range 31).all (fun j => reservedCheck (vector (4392+j))) = true := by decide +kernel

 theorem vector_reserved (i : Nat) (lo : 4392 ≤ i) (hi : i < 4423) : ReservedInstruction (vector i) := by
  apply reservedCheck_sound
  have checked := List.all_eq_true.mp vector_reserved_checked (i-4392) (List.mem_range.mpr (by omega))
  simpa only [Nat.add_sub_of_le lo] using checked

#print axioms vector_reserved
end SDscan.Split.Quote
