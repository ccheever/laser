import Validator.Showcase.LexerCore.RootIndentScan.Allocation.Part03

/-!
[inferred] Serial bounded allocation certificates for the frozen scan frame.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compose literal metadata in bounded kernel reductions.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

theorem allocation304 : allocationPrefix 304 =
    (indexedBindings LaserFragment.fn_934.locals).take 304 := by
  rw [show 304 = 288+16 from rfl,allocation_add,allocation288]
  decide

theorem allocation320 : allocationPrefix 320 =
    (indexedBindings LaserFragment.fn_934.locals).take 320 := by
  rw [show 320 = 304+16 from rfl,allocation_add,allocation304]
  decide

theorem allocation336 : allocationPrefix 336 =
    (indexedBindings LaserFragment.fn_934.locals).take 336 := by
  rw [show 336 = 320+16 from rfl,allocation_add,allocation320]
  decide

theorem allocation352 : allocationPrefix 352 =
    (indexedBindings LaserFragment.fn_934.locals).take 352 := by
  rw [show 352 = 336+16 from rfl,allocation_add,allocation336]
  decide

#print axioms allocation352
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
