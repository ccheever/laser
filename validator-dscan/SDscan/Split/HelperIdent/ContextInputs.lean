import SDscan.Split.HelperIdent.ContextInitial
import SPromote.ScalarFrame

/-! [inferred] Checked live values cover actual scalar instruction inputs.
-- @ref LLP 0002.003#34-producers — relate physical operands before executing unchanged contextual words.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem ordinary_form (index : Nat) (f : Facts index) (notGate : gate index = false) (notAt : atCall index = false) : ordinaryForm index = true := by
  simpa only [notGate,notAt,Bool.false_or,Bool.false_eq_true,↓reduceIte] using f.ordinary

theorem ordinary_effect (index : Nat) (f : Facts index) (notGate : gate index = false) (notAt : atCall index = false) :
    ∃ summary, SPromote.Static.effects (Typing.instruction index) = some summary := by
  have form := ordinary_form index f notGate notAt
  simp only [ordinaryForm,Bool.and_eq_true] at form
  cases shape : SPromote.Static.effects (Typing.instruction index) with
  | none =>
      simp only [shape,Option.isSome_none,Bool.false_eq_true] at form
      exact False.elim form.1.1
  | some summary => exact ⟨summary,rfl⟩

theorem ordinary_inputs (run : Run 0) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : Pair run index source target) (f : Facts index) (notGate : gate index = false) (notAt : atCall index = false)
    (summary : SPromote.Static.Effects) (shape : SPromote.Static.effects (Typing.instruction index) = some summary) :
    SPromote.PureSound.EqualInputs summary.uses source.machine target.machine := by
  have demanded (q : Nat) (small : q < 34) (member : q ∈ summary.uses) : q ∈ (row index).live := by
    apply f.usesLive q
    simp only [uses,notGate,notAt,Bool.false_eq_true,↓reduceIte,shape,Option.map_some,Option.getD_some,List.mem_filter]
    exact ⟨member,decide_eq_true small⟩
  exact ⟨fun q member => register run index source target pair q (demanded q.val (by have := q.isLt; omega) member),
    fun member => flags run index source target pair (demanded 32 (by decide) member)⟩

theorem definition_subset (index : Nat) (notGate : gate index = false) (notAt : atCall index = false)
    (summary : SPromote.Static.Effects) (shape : SPromote.Static.effects (Typing.instruction index) = some summary) :
    ∀ q ∈ definitions index, q ∈ summary.definitions := by
  intro q member
  unfold definitions at member
  simp only [notGate,notAt,Bool.false_eq_true,↓reduceIte] at member
  cases instr : Typing.instruction index <;> simp only [instr] at member shape
  all_goals first
    | (rename_i link off; cases link with
       | false => simp only [shape,Option.map_some,Option.getD_some,List.mem_filter] at member; exact member.1
       | true =>
         have same := Option.some.inj shape
         rw [←same]
         have eq : q = 30 := List.mem_singleton.mp member
         subst q
         decide +kernel)
    | (simp only [shape,Option.map_some,Option.getD_some,List.mem_filter] at member; exact member.1)

 theorem ordinary_reserved (index : Nat) (bound : index < 4359) : ReservedInstruction (Typing.instruction index) := by
  apply SShape.shaped_placement.2.2.2.2.2.2.2.2.2.2.1
  exact List.mem_of_getElem? (SShape.Lookup.target index bound)

#print axioms ordinary_inputs
end SDscan.Split.HelperIdent.Contextual
