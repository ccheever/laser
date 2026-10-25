import Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part01

/-!
[inferred] Serial bounded allocation certificates for the frozen scan frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose literal metadata in bounded kernel reductions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

theorem allocation176 : allocationPrefix 176 =
    (indexedBindings LaserFragment.fn_934.locals).take 176 := by
  rw [show 176 = 160+16 from rfl,allocation_add,allocation160]
  decide

theorem allocation192 : allocationPrefix 192 =
    (indexedBindings LaserFragment.fn_934.locals).take 192 := by
  rw [show 192 = 176+16 from rfl,allocation_add,allocation176]
  decide

theorem allocation208 : allocationPrefix 208 =
    (indexedBindings LaserFragment.fn_934.locals).take 208 := by
  rw [show 208 = 192+16 from rfl,allocation_add,allocation192]
  decide

theorem allocation224 : allocationPrefix 224 =
    (indexedBindings LaserFragment.fn_934.locals).take 224 := by
  rw [show 224 = 208+16 from rfl,allocation_add,allocation208]
  decide

#print axioms allocation224
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
