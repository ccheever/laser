import Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part04

/-!
[inferred] Serial bounded allocation certificates for the frozen scan frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose literal metadata in bounded kernel reductions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

theorem allocation368 : allocationPrefix 368 =
    (indexedBindings LaserFragment.fn_934.locals).take 368 := by
  rw [show 368 = 352+16 from rfl,allocation_add,allocation352]
  decide

theorem allocation384 : allocationPrefix 384 =
    (indexedBindings LaserFragment.fn_934.locals).take 384 := by
  rw [show 384 = 368+16 from rfl,allocation_add,allocation368]
  decide

theorem allocation400 : allocationPrefix 400 =
    (indexedBindings LaserFragment.fn_934.locals).take 400 := by
  rw [show 400 = 384+16 from rfl,allocation_add,allocation384]
  decide

theorem allocation416 : allocationPrefix 416 =
    (indexedBindings LaserFragment.fn_934.locals).take 416 := by
  rw [show 416 = 400+16 from rfl,allocation_add,allocation400]
  decide

#print axioms allocation416
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
