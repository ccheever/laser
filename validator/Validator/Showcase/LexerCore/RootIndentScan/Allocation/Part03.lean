import Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part02

/-!
[inferred] Serial bounded allocation certificates for the frozen scan frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose literal metadata in bounded kernel reductions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

theorem allocation240 : allocationPrefix 240 =
    (indexedBindings LaserFragment.fn_934.locals).take 240 := by
  rw [show 240 = 224+16 from rfl,allocation_add,allocation224]
  decide

theorem allocation256 : allocationPrefix 256 =
    (indexedBindings LaserFragment.fn_934.locals).take 256 := by
  rw [show 256 = 240+16 from rfl,allocation_add,allocation240]
  decide

theorem allocation272 : allocationPrefix 272 =
    (indexedBindings LaserFragment.fn_934.locals).take 272 := by
  rw [show 272 = 256+16 from rfl,allocation_add,allocation256]
  decide

theorem allocation288 : allocationPrefix 288 =
    (indexedBindings LaserFragment.fn_934.locals).take 288 := by
  rw [show 288 = 272+16 from rfl,allocation_add,allocation272]
  decide

#print axioms allocation288
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
