import Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part05

/-!
[inferred] Serial bounded allocation certificates for the frozen scan frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose literal metadata in bounded kernel reductions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

theorem allocation432 : allocationPrefix 432 =
    (indexedBindings LaserFragment.fn_934.locals).take 432 := by
  rw [show 432 = 416+16 from rfl,allocation_add,allocation416]
  decide

theorem allocation448 : allocationPrefix 448 =
    (indexedBindings LaserFragment.fn_934.locals).take 448 := by
  rw [show 448 = 432+16 from rfl,allocation_add,allocation432]
  decide

theorem allocation455 : allocationPrefix 455 =
    (indexedBindings LaserFragment.fn_934.locals).take 455 := by
  rw [show 455 = 448+7 from rfl,allocation_add,allocation448]
  decide

#print axioms allocation455
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
