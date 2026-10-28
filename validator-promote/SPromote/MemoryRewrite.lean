import SPromote.Sequential
import SPromote.ContextMemory

/-!
[inferred] An indirect memory instruction is unchanged by private-home
promotion; the exact target row therefore keeps its typed scalar form.
-- @ref LLP 0002.003#118-s4-the-route — bind indirect-memory simulation to the emitted target word.
-/
namespace SPromote.MemoryRewrite
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem expected (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) :
    TargetCheck.expected (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) =
      .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) := by
  rcases rn with ⟨rn,bound⟩
  match rn with
  | 0 => cases size <;> rfl
  | 1 => cases size <;> rfl
  | 2 => cases size <;> rfl
  | 3 => cases size <;> rfl
  | 4 => cases size <;> rfl
  | 5 => cases size <;> rfl
  | 6 => exact False.elim (nonframe rfl)
  | 7 => cases size <;> rfl
  | 8 => cases size <;> rfl
  | 9 => cases size <;> rfl
  | 10 => cases size <;> rfl
  | 11 => cases size <;> rfl
  | 12 => cases size <;> rfl
  | 13 => cases size <;> rfl
  | 14 => cases size <;> rfl
  | 15 => cases size <;> rfl
  | 16 => cases size <;> rfl
  | 17 => cases size <;> rfl
  | 18 => cases size <;> rfl
  | 19 => cases size <;> rfl
  | 20 => cases size <;> rfl
  | 21 => cases size <;> rfl
  | 22 => cases size <;> rfl
  | 23 => cases size <;> rfl
  | 24 => cases size <;> rfl
  | 25 => cases size <;> rfl
  | 26 => cases size <;> rfl
  | 27 => cases size <;> rfl
  | 28 => cases size <;> rfl
  | 29 => cases size <;> rfl
  | 30 => cases size <;> rfl
  | n+31 => omega

theorem main (context index position : Nat) (raw : Static.Row) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (checked : Sequential.Checks position raw context index (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)))
    (nonframe : rn.val ≠ 6) :
    Target.instructionAt (Target.point index) = .memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset) := by
  have main := RewriteSound.main raw _ checked.rewrite
  rw [checked.rawIndex,checked.empty,List.length_nil,Nat.add_zero,expected load size rt rn offset nonframe] at main
  exact main

#print axioms main
end SPromote.MemoryRewrite
