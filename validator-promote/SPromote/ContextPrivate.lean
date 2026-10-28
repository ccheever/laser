import SPromote.ContextPure
import SPromote.PrivateSteps
import SPromote.Checked

/-!
[inferred] A single checked private-load/store shape supplies every demand and
interference premise of the concrete machine laws. Literal sites need only
supply the source instruction, the chosen color and the checked context row.
-- @ref LLP 0002.003#118-s4-the-route — share semantic private-home proofs across all concrete accesses.
-/
namespace SPromote.ContextPrivate
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement Static
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem load_effects (row : Context.Row) (destination : Fin 31) (index : Fin words)
    (ordinary : destination.val ≠ 30)
    (checked : Context.demandEffects row (.memory true .x (Recipe.reg destination) 6
      (.offset (BitVec.ofNat 64 (8*index.val)))) = some ⟨row.uses,row.definitions⟩)
    (bound : 8*index.val < 2^64) :
    row.definitions = [destination.val] ∧
      (destination.val ∈ row.out → ScalarMachine.slotName index ∈ row.uses) := by
  have value : (BitVec.ofNat 64 (8*index.val)).toNat = 8*index.val := by
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]
  change (if (Recipe.reg destination).toNat = 30 then some ⟨[6],[]⟩ else
    some (normalize ⟨[6]++(if Context.liveOut row (Recipe.reg destination).toNat then
      [100000+(BitVec.ofNat 64 (8*index.val)).toNat] else []),
      Context.dataRegister (Recipe.reg destination)⟩)) = some ⟨row.uses,row.definitions⟩ at checked
  rw [Recipe.reg_toNat,if_neg ordinary,value] at checked
  have same := Option.some.inj checked
  have outputs := congrArg Effects.definitions same
  have inputs := congrArg Effects.uses same
  dsimp only at inputs outputs
  constructor
  · simpa [normalize,Context.dataRegister,register,destination.isLt,ordinary,ordered,Static.insert] using outputs.symm
  · intro demanded
    have live : Context.liveOut row destination.val = true := by
      simpa only [Context.liveOut,List.contains_iff_mem] using demanded
    have member : ScalarMachine.slotName index ∈
        (normalize ⟨[6]++[100000+8*index.val],Context.dataRegister (Recipe.reg destination)⟩).uses := by
      simp [ScalarMachine.slotName]
    rw [←inputs]
    simpa only [live,↓reduceIte] using member

theorem store_effects (row : Context.Row) (input : Fin 31) (index : Fin words)
    (ordinary : input.val ≠ 30)
    (checked : Context.demandEffects row (.memory false .x (Recipe.reg input) 6
      (.offset (BitVec.ofNat 64 (8*index.val)))) = some ⟨row.uses,row.definitions⟩)
    (bound : 8*index.val < 2^64) :
    row.definitions = [ScalarMachine.slotName index] ∧
      (ScalarMachine.slotName index ∈ row.out → input.val ∈ row.uses) := by
  have value : (BitVec.ofNat 64 (8*index.val)).toNat = 8*index.val := by
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound]
  change (if (Recipe.reg input).toNat = 30 then some ⟨[6],[]⟩ else
    some (normalize ⟨[6]++(if Context.liveOut row (100000+(BitVec.ofNat 64 (8*index.val)).toNat)
      then Context.dataRegister (Recipe.reg input) else []),
      [100000+(BitVec.ofNat 64 (8*index.val)).toNat]⟩)) = some ⟨row.uses,row.definitions⟩ at checked
  rw [Recipe.reg_toNat,if_neg ordinary,value] at checked
  have same := Option.some.inj checked
  have outputs := congrArg Effects.definitions same
  have inputs := congrArg Effects.uses same
  dsimp only at inputs outputs
  constructor
  · simpa [normalize,ScalarMachine.slotName,ordered,Static.insert] using outputs.symm
  · intro demanded
    have live : Context.liveOut row (100000+8*index.val) = true := by
      simpa only [Context.liveOut,ScalarMachine.slotName,List.contains_iff_mem] using demanded
    rw [←inputs]
    simp [live,normalize,Context.dataRegister,register,input.isLt,ordinary]

theorem promoted_load (position : Nat) (row : Context.Row) (base : Addr)
    (source target : Arm64.State) (destination allocated : Fin 31) (index : Fin words)
    (valid : Checked.RowValid position row (.memory true .x (Recipe.reg destination) 6
      (.offset (BitVec.ofNat 64 (8*index.val)))))
    (ordinary : destination.val ≠ 30) (bound : 8*index.val < 2^64)
    (frameBase : source.x 6 = base)
    (slotPlan : Context.plan row.context (ScalarMachine.slotName index) = allocated.val)
    (related : Related (Context.plan row.context) row.live
      (WordView.view words base source) (WordView.view words base target)) :
    Related (Context.plan row.context) row.out
      (WordView.view words base (Arm64.exec (.memory true .x (Recipe.reg destination) 6
        (.offset (BitVec.ofNat 64 (8*index.val)))) source))
      (WordView.view words base (Arm64.exec (Recipe.move destination allocated) target)) := by
  obtain ⟨definitions,needed⟩ := load_effects row destination index ordinary valid.effects bound
  have checked := ContextSound.placement_valid row valid.placement
  apply ScalarMachine.promoted_load base source target (Context.plan row.context) row.live row.out
    destination allocated index frameBase
    (ContextPure.plan_physical row.context destination.val (by have := destination.isLt; omega)) slotPlan related
  · intro q member different
    exact checked.carriedLive q member (by simpa only [definitions,List.mem_singleton] using different)
  · exact checked.writesSafe destination.val (by simp [definitions])
  · intro demanded
    exact checked.inputsLive _ (needed demanded)

theorem promoted_store (position : Nat) (row : Context.Row) (base : Addr)
    (source target : Arm64.State) (input allocated : Fin 31) (index : Fin words)
    (valid : Checked.RowValid position row (.memory false .x (Recipe.reg input) 6
      (.offset (BitVec.ofNat 64 (8*index.val)))))
    (ordinary : input.val ≠ 30) (bound : 8*index.val < 2^64)
    (frameBase : source.x 6 = base) (nowrap : base.toNat+8*words ≤ 2^64)
    (slotPlan : Context.plan row.context (ScalarMachine.slotName index) = allocated.val)
    (related : Related (Context.plan row.context) row.live
      (WordView.view words base source) (WordView.view words base target)) :
    Related (Context.plan row.context) row.out
      (WordView.view words base (Arm64.exec (.memory false .x (Recipe.reg input) 6
        (.offset (BitVec.ofNat 64 (8*index.val)))) source))
      (WordView.view words base (Arm64.exec (Recipe.move allocated input) target)) := by
  obtain ⟨definitions,needed⟩ := store_effects row input index ordinary valid.effects bound
  have checked := ContextSound.placement_valid row valid.placement
  apply ScalarMachine.promoted_store base source target (Context.plan row.context) row.live row.out
    input allocated index frameBase nowrap
    (ContextPure.plan_physical row.context input.val (by have := input.isLt; omega)) slotPlan related
  · intro q member different
    exact checked.carriedLive q member (by simpa only [definitions,List.mem_singleton] using different)
  · exact checked.writesSafe _ (by simp [definitions])
  · intro demanded
    exact checked.inputsLive _ (needed demanded)

#print axioms promoted_load
#print axioms promoted_store
end SPromote.ContextPrivate
