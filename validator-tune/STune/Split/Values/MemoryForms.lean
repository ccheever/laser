import STune.Split.Values.Fields

/-!
[inferred] Actual memory instruction forms exclude vector payloads, writeback,
and LR as an address operand. Saved links retain their direct frame form.
-- @ref LLP 0002.003#34-producers — expose checked memory constructor restrictions.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem memory_form (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (checked : instructionForm (.memory load size rt rn mode) = true) :
    size ≠ .q ∧ plain mode ∧ rn.toNat ≠ 30 ∧
      (∀ register extension amount, mode = .reg register extension amount → register.toNat ≠ 30) := by
  simp only [instructionForm] at checked
  by_cases link : rt = 30
  · rw [if_pos link] at checked
    cases mode with
    | offset offset =>
      obtain ⟨rfl,rfl,_member⟩ := of_decide_eq_true checked
      exact ⟨by decide,⟨offset,Or.inl rfl⟩,by decide,by intros; contradiction⟩
    | _ => contradiction
  · rw [if_neg link] at checked
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    cases mode with
    | offset offset => exact ⟨checked.1.1,⟨offset,Or.inl rfl⟩,checked.1.2,by intros; contradiction⟩
    | reg register extension amount =>
      cases extension <;> simp only at checked <;> try (cases checked.2)
      refine ⟨checked.1.1,⟨0,Or.inr ⟨register,_,amount,rfl⟩⟩,checked.1.2,?_⟩
      intro other ext shift equal
      cases equal
      exact of_decide_eq_true checked.2
    | pre offset | post offset => simp only at checked; cases checked.2

theorem memory_address (values : Symbolic.Pair) (environment : Environment) (source target : Arm64.State)
    (left : Holds values.source environment source) (right : Holds values.target environment target)
    (load : Bool) (size : Arm64.Size) (rt rn dst base : Reg) (mode addr : Address) (term : Term)
    (sourceForm : instructionForm (.memory load size rt rn mode) = true)
    (targetForm : instructionForm (.memory load size dst base addr) = true)
    (sourceAddress : Symbolic.address rn mode values.source = some term)
    (targetAddress : Symbolic.address base addr values.target = some term) :
    (Arm64.address source rn mode).1 = (Arm64.address target base addr).1 := by
  have first := memory_form load size rt rn mode sourceForm
  have second := memory_form load size dst base addr targetForm
  exact (address_holds rn mode values.source term environment source left first.2.2.1 first.2.2.2 sourceAddress).symm.trans
    (address_holds base addr values.target term environment target right second.2.2.1 second.2.2.2 targetAddress)

theorem load_link_frame (state : Arm64.State) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (form : plain mode) (ordinary : rt ≠ 30) :
    (Arm64.exec (.memory true size rt rn mode) state).x 30 = state.x 30 := by
  have other : (30 : Nat) ≠ rt.toNat := by
    intro same
    exact ordinary (BitVec.eq_of_toNat_eq same.symm)
  have actual := load_view state size rt rn mode scalar form 30 (Or.inl (by decide))
  have viewValue (machine : Arm64.State) : SClean.Expressions.view machine 30 = machine.x 30 := rfl
  rw [viewValue,viewValue,if_neg other] at actual
  exact actual

theorem store_link_frame (state : Arm64.State) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (scalar : size ≠ .q) (form : plain mode) :
    (Arm64.exec (.memory false size rt rn mode) state).x 30 = state.x 30 := by
  rw [store_state state size rt rn mode scalar form]

#print axioms memory_address
end STune.Split.Values
