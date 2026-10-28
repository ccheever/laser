import SPromote.ContextRetained
import SPromote.AccessClass

/-!
[inferred] Unchanged indirect scalar accesses always demand their address
register; stores demand their payload, and demanded eight-byte loads retain
all address-taken private words.
-- @ref LLP 0002.003#118-s4-the-route — justify the memory simulation's address and borrowed-word reads.
-/
namespace SPromote.ContextMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem demand (row : Context.Row) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) :
    Context.demandEffects row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) =
      some (Static.normalize ⟨Static.register (Recipe.reg rn) ++ [] ++
        (if load then (if size == .x && Context.liveOut row (Recipe.reg rt).toNat then Context.taken else [])
          else Context.dataRegister (Recipe.reg rt)),
        if load then Context.dataRegister (Recipe.reg rt) else []⟩) := by
  rcases rn with ⟨rn,bound⟩
  match rn with
  | 0 => cases size <;> cases load <;> rfl
  | 1 => cases size <;> cases load <;> rfl
  | 2 => cases size <;> cases load <;> rfl
  | 3 => cases size <;> cases load <;> rfl
  | 4 => cases size <;> cases load <;> rfl
  | 5 => cases size <;> cases load <;> rfl
  | 6 => exact False.elim (nonframe rfl)
  | 7 => cases size <;> cases load <;> rfl
  | 8 => cases size <;> cases load <;> rfl
  | 9 => cases size <;> cases load <;> rfl
  | 10 => cases size <;> cases load <;> rfl
  | 11 => cases size <;> cases load <;> rfl
  | 12 => cases size <;> cases load <;> rfl
  | 13 => cases size <;> cases load <;> rfl
  | 14 => cases size <;> cases load <;> rfl
  | 15 => cases size <;> cases load <;> rfl
  | 16 => cases size <;> cases load <;> rfl
  | 17 => cases size <;> cases load <;> rfl
  | 18 => cases size <;> cases load <;> rfl
  | 19 => cases size <;> cases load <;> rfl
  | 20 => cases size <;> cases load <;> rfl
  | 21 => cases size <;> cases load <;> rfl
  | 22 => cases size <;> cases load <;> rfl
  | 23 => cases size <;> cases load <;> rfl
  | 24 => cases size <;> cases load <;> rfl
  | 25 => cases size <;> cases load <;> rfl
  | 26 => cases size <;> cases load <;> rfl
  | 27 => cases size <;> cases load <;> rfl
  | 28 => cases size <;> cases load <;> rfl
  | 29 => cases size <;> cases load <;> rfl
  | 30 => cases size <;> cases load <;> rfl
  | n+31 => omega

theorem simplified (row : Context.Row) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) :
    Context.demandEffects row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) =
      some (Static.normalize ⟨[rn.val] ++
        (if load then (if size == .x && Context.liveOut row rt.val then Context.taken else []) else [rt.val]),
        if load then [rt.val] else []⟩) := by
  rw [demand row load size rt rn offset nonframe]
  simp [Static.register,Recipe.reg_toNat,rn.isLt,rt.isLt,Context.dataRegister,ordinary]

theorem load_effects (row : Context.Row) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (checked : Context.demandEffects row (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = some ⟨row.uses,row.definitions⟩) :
    row.definitions = [rt.val] ∧ rn.val ∈ row.uses ∧
      (size = .x → rt.val ∈ row.out → ∀ location ∈ Context.taken, location ∈ row.uses) := by
  rw [simplified row true size rt rn offset nonframe ordinary] at checked
  have equal := Option.some.inj checked
  have outputs := congrArg Static.Effects.definitions equal
  have inputs := congrArg Static.Effects.uses equal
  dsimp only at inputs outputs
  refine ⟨?_,?_,?_⟩
  · simpa [Static.normalize,Static.ordered,Static.insert] using outputs.symm
  · rw [←inputs]
    simp
  · intro scalar demanded location member
    have live : Context.liveOut row rt.val = true := by simpa only [Context.liveOut,List.contains_iff_mem] using demanded
    rw [←inputs]
    simp only [scalar,beq_self_eq_true,live,Bool.true_and,ite_true,SummarySound.mem_normalize_uses,List.mem_append]
    exact Or.inr member

theorem store_effects (row : Context.Row) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30)
    (checked : Context.demandEffects row (.memory false size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = some ⟨row.uses,row.definitions⟩) :
    row.definitions = [] ∧ rn.val ∈ row.uses ∧ rt.val ∈ row.uses := by
  rw [simplified row false size rt rn offset nonframe ordinary] at checked
  have equal := Option.some.inj checked
  have outputs := congrArg Static.Effects.definitions equal
  have inputs := congrArg Static.Effects.uses equal
  dsimp only at inputs outputs
  refine ⟨outputs.symm,?_,?_⟩
  · rw [←inputs]; simp
  · rw [←inputs]; simp

theorem physical (position : Nat) (row : Context.Row) (instruction : Arm64.Instr) (frame : Addr)
    (source target : Arm64.State) (valid : Checked.RowValid position row instruction)
    (related : Related (Context.plan row.context) row.live (WordView.view 3238 frame source) (WordView.view 3238 frame target))
    (register : Fin 31) (needed : register.val ∈ row.uses) : source.x register = target.x register := by
  have placed := related register.val (Checked.uses_live position row instruction valid register.val needed)
  simpa only [ContextPure.plan_physical row.context register.val (by have := register.isLt; omega),WordView.register] using placed

#print axioms load_effects
#print axioms store_effects
end SPromote.ContextMemory
