import Validator.Showcase.LexerCore.RootIndentScan.Allocation

/-!
[inferred] Serial bounded allocation certificates for the frozen scan frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose literal metadata in bounded kernel reductions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

theorem allocation48 : allocationPrefix 48 =
    (indexedBindings LaserFragment.fn_934.locals).take 48 := by
  rw [show 48 = 32+16 from rfl,allocation_add,allocation32]
  decide

theorem allocation64 : allocationPrefix 64 =
    (indexedBindings LaserFragment.fn_934.locals).take 64 := by
  rw [show 64 = 48+16 from rfl,allocation_add,allocation48]
  decide

theorem allocation80 : allocationPrefix 80 =
    (indexedBindings LaserFragment.fn_934.locals).take 80 := by
  rw [show 80 = 64+16 from rfl,allocation_add,allocation64]
  decide

theorem allocation96 : allocationPrefix 96 =
    (indexedBindings LaserFragment.fn_934.locals).take 96 := by
  rw [show 96 = 80+16 from rfl,allocation_add,allocation80]
  decide

#print axioms allocation96
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
