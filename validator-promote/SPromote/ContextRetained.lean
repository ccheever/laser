import SPromote.ContextPrivate
import SPromote.ContextControl

/-!
[inferred] Retained ordinary homes use the same demand/interference checks as
promoted homes. Saved links are excluded from the ordinary data demand set.
-- @ref LLP 0002.003#118-s4-the-route — retain actual memory copies without requiring dead-value equality.
-/
namespace SPromote.ContextRetained
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement Static
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem load (position : Nat) (row : Context.Row) (base : Addr)
    (source target : Arm64.State) (destination : Fin 31) (slot : Fin words)
    (valid : Checked.RowValid position row (.memory true .x (Recipe.reg destination) 6
      (.offset (BitVec.ofNat 64 (8*slot.val)))))
    (ordinary : destination.val ≠ 30) (bound : 8*slot.val < 2^64)
    (sourceBase : source.x 6 = base) (targetBase : target.x 6 = base)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (slotPlan : Context.plan row.context (ScalarMachine.slotName slot) = ScalarMachine.slotName slot)
    (related : Related (Context.plan row.context) row.live
      (WordView.view words base source) (WordView.view words base target)) :
    Related (Context.plan row.context) row.out
      (WordView.view words base (Arm64.exec (.memory true .x (Recipe.reg destination) 6
        (.offset (BitVec.ofNat 64 (8*slot.val)))) source))
      (WordView.view words base (Arm64.exec (.memory true .x (Recipe.reg destination) 6
        (.offset (BitVec.ofNat 64 (8*slot.val)))) target)) := by
  obtain ⟨definitions,needed⟩ := ContextPrivate.load_effects row destination slot ordinary valid.effects bound
  have checked := ContextSound.placement_valid row valid.placement
  apply PrivateSteps.retained_load base source target (Context.plan row.context) row.live row.out destination slot
    sourceBase targetBase nowrap
    (ContextPure.plan_physical row.context destination.val (by have := destination.isLt; omega)) slotPlan related
  · intro q member different
    exact checked.carriedLive q member (by simpa only [definitions,List.mem_singleton] using different)
  · exact checked.writesSafe _ (by simp [definitions])
  · intro demanded
    exact checked.inputsLive _ (needed demanded)

theorem store (position : Nat) (row : Context.Row) (base : Addr)
    (source target : Arm64.State) (input : Fin 31) (slot : Fin words)
    (valid : Checked.RowValid position row (.memory false .x (Recipe.reg input) 6
      (.offset (BitVec.ofNat 64 (8*slot.val)))))
    (ordinary : input.val ≠ 30) (bound : 8*slot.val < 2^64)
    (sourceBase : source.x 6 = base) (targetBase : target.x 6 = base)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (slotPlan : Context.plan row.context (ScalarMachine.slotName slot) = ScalarMachine.slotName slot)
    (related : Related (Context.plan row.context) row.live
      (WordView.view words base source) (WordView.view words base target)) :
    Related (Context.plan row.context) row.out
      (WordView.view words base (Arm64.exec (.memory false .x (Recipe.reg input) 6
        (.offset (BitVec.ofNat 64 (8*slot.val)))) source))
      (WordView.view words base (Arm64.exec (.memory false .x (Recipe.reg input) 6
        (.offset (BitVec.ofNat 64 (8*slot.val)))) target)) := by
  obtain ⟨definitions,needed⟩ := ContextPrivate.store_effects row input slot ordinary valid.effects bound
  have checked := ContextSound.placement_valid row valid.placement
  apply PrivateSteps.retained_store base source target (Context.plan row.context) row.live row.out input slot
    sourceBase targetBase nowrap
    (ContextPure.plan_physical row.context input.val (by have := input.isLt; omega)) slotPlan related
  · intro q member different
    exact checked.carriedLive q member (by simpa only [definitions,List.mem_singleton] using different)
  · exact checked.writesSafe _ (by simp [definitions])
  · intro demanded
    exact checked.inputsLive _ (needed demanded)

theorem link_definitions (position : Nat) (row : Context.Row) (load : Bool) (slot : Fin words)
    (valid : Checked.RowValid position row (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val))))) :
    row.definitions = [] := by
  have effects := valid.effects
  change some (Effects.mk [6] []) = some ⟨row.uses,row.definitions⟩ at effects
  exact (congrArg Effects.definitions (Option.some.inj effects)).symm

theorem link (position : Nat) (row : Context.Row) (base : Addr)
    (source target : Arm64.State) (load : Bool) (slot : Fin words)
    (valid : Checked.RowValid position row (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))))
    (sourceBase : source.x 6 = base) (targetBase : target.x 6 = base)
    (nowrap : base.toNat+8*words ≤ 2^64)
    (outside : ∀ q ∈ row.out, q ≠ ScalarMachine.slotName slot ∧ Context.plan row.context q ≠ ScalarMachine.slotName slot)
    (related : Related (Context.plan row.context) row.live
      (WordView.view words base source) (WordView.view words base target)) :
    Related (Context.plan row.context) row.out
      (WordView.view words base (Arm64.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source))
      (WordView.view words base (Arm64.exec (.memory load .x 30 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target)) := by
  have out := ContextSound.no_write row _ _ (link_definitions position row load slot valid) valid.placement related
  intro q member
  have named := ContextControl.names_out position row _ valid q member
  have noLink := (Names.valid_name q named).2
  have noPlan := Names.no_link row.context q named
  cases load with
  | false =>
    rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,
      ScalarMachine.store_view base source 30 slot sourceBase nowrap,
      ScalarMachine.store_view base target 30 slot targetBase nowrap]
    simp only [copy]
    rw [write_other _ _ _ _ (outside q member).1,write_other _ _ _ _ (outside q member).2]
    exact out q member
  | true =>
    rw [show (30 : Arm64.Reg) = Recipe.reg 30 from rfl,
      ScalarMachine.load_view base source 30 slot sourceBase,
      ScalarMachine.load_view base target 30 slot targetBase]
    simp only [copy,show (30 : Fin 31).val = 30 from rfl]
    rw [write_other _ _ _ _ noLink,write_other _ _ _ _ noPlan]
    exact out q member

#print axioms load
#print axioms store
#print axioms link
end SPromote.ContextRetained
