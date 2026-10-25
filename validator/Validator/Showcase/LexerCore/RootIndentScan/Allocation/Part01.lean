import Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part00

/-!
[inferred] Serial bounded allocation certificates for the frozen scan frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose literal metadata in bounded kernel reductions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

theorem allocation112 : allocationPrefix 112 =
    (indexedBindings LaserFragment.fn_934.locals).take 112 := by
  rw [show 112 = 96+16 from rfl,allocation_add,allocation96]
  decide

theorem allocation128 : allocationPrefix 128 =
    (indexedBindings LaserFragment.fn_934.locals).take 128 := by
  rw [show 128 = 112+16 from rfl,allocation_add,allocation112]
  decide

theorem allocation144 : allocationPrefix 144 =
    (indexedBindings LaserFragment.fn_934.locals).take 144 := by
  rw [show 144 = 128+16 from rfl,allocation_add,allocation128]
  decide

theorem allocation160 : allocationPrefix 160 =
    (indexedBindings LaserFragment.fn_934.locals).take 160 := by
  rw [show 160 = 144+16 from rfl,allocation_add,allocation144]
  decide

#print axioms allocation160
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
