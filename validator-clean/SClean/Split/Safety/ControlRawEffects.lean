import SClean.ControlRows

/-!
[inferred] Finite physical-register cases expose exact control read sets.
-- @ref LLP 0002.003#34-producers — derive actual control inputs from typed ISA effects.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Demand.proposal

theorem comparison_raw_effects (row : Demand.Row) (width : Arm64.Width) (nonzero : Bool)
    (register : Fin 31) (offset : Addr) (nonlink : register.val ≠ 30) :
    Demand.effects row (.compareBranch width nonzero (Recipe.reg register) offset) =
      some (SPromote.Static.Effects.mk [register.val] []) := by
  rcases register with ⟨register,bound⟩
  match register with
  | 0 => cases width <;> cases nonzero <;> rfl
  | 1 => cases width <;> cases nonzero <;> rfl
  | 2 => cases width <;> cases nonzero <;> rfl
  | 3 => cases width <;> cases nonzero <;> rfl
  | 4 => cases width <;> cases nonzero <;> rfl
  | 5 => cases width <;> cases nonzero <;> rfl
  | 6 => cases width <;> cases nonzero <;> rfl
  | 7 => cases width <;> cases nonzero <;> rfl
  | 8 => cases width <;> cases nonzero <;> rfl
  | 9 => cases width <;> cases nonzero <;> rfl
  | 10 => cases width <;> cases nonzero <;> rfl
  | 11 => cases width <;> cases nonzero <;> rfl
  | 12 => cases width <;> cases nonzero <;> rfl
  | 13 => cases width <;> cases nonzero <;> rfl
  | 14 => cases width <;> cases nonzero <;> rfl
  | 15 => cases width <;> cases nonzero <;> rfl
  | 16 => cases width <;> cases nonzero <;> rfl
  | 17 => cases width <;> cases nonzero <;> rfl
  | 18 => cases width <;> cases nonzero <;> rfl
  | 19 => cases width <;> cases nonzero <;> rfl
  | 20 => cases width <;> cases nonzero <;> rfl
  | 21 => cases width <;> cases nonzero <;> rfl
  | 22 => cases width <;> cases nonzero <;> rfl
  | 23 => cases width <;> cases nonzero <;> rfl
  | 24 => cases width <;> cases nonzero <;> rfl
  | 25 => cases width <;> cases nonzero <;> rfl
  | 26 => cases width <;> cases nonzero <;> rfl
  | 27 => cases width <;> cases nonzero <;> rfl
  | 28 => cases width <;> cases nonzero <;> rfl
  | 29 => cases width <;> cases nonzero <;> rfl
  | 30 => exact False.elim (nonlink rfl)
  | n+31 => omega

theorem test_raw_effects (row : Demand.Row) (nonzero : Bool)
    (register : Fin 31) (bit : Nat) (offset : Addr) (nonlink : register.val ≠ 30) :
    Demand.effects row (.testBranch nonzero (Recipe.reg register) bit offset) =
      some (SPromote.Static.Effects.mk [register.val] []) := by
  rcases register with ⟨register,bound⟩
  match register with
  | 0 => cases nonzero <;> rfl
  | 1 => cases nonzero <;> rfl
  | 2 => cases nonzero <;> rfl
  | 3 => cases nonzero <;> rfl
  | 4 => cases nonzero <;> rfl
  | 5 => cases nonzero <;> rfl
  | 6 => cases nonzero <;> rfl
  | 7 => cases nonzero <;> rfl
  | 8 => cases nonzero <;> rfl
  | 9 => cases nonzero <;> rfl
  | 10 => cases nonzero <;> rfl
  | 11 => cases nonzero <;> rfl
  | 12 => cases nonzero <;> rfl
  | 13 => cases nonzero <;> rfl
  | 14 => cases nonzero <;> rfl
  | 15 => cases nonzero <;> rfl
  | 16 => cases nonzero <;> rfl
  | 17 => cases nonzero <;> rfl
  | 18 => cases nonzero <;> rfl
  | 19 => cases nonzero <;> rfl
  | 20 => cases nonzero <;> rfl
  | 21 => cases nonzero <;> rfl
  | 22 => cases nonzero <;> rfl
  | 23 => cases nonzero <;> rfl
  | 24 => cases nonzero <;> rfl
  | 25 => cases nonzero <;> rfl
  | 26 => cases nonzero <;> rfl
  | 27 => cases nonzero <;> rfl
  | 28 => cases nonzero <;> rfl
  | 29 => cases nonzero <;> rfl
  | 30 => exact False.elim (nonlink rfl)
  | n+31 => omega

end SClean.Split.Safety
