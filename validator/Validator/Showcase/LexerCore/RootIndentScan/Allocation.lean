import Validator.Showcase.LexerCore.RootIndentScan.StateBundle
import Validator.Showcase.LexerCore.Rules.FrameLayout
import Validator.Showcase.LexerCore.EndpointMetadata



/-!
[inferred] Bound kernel reduction by composing sixteen-local allocation
chunks. The frozen constructor and allocation algorithm remain unchanged.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — literal allocation metadata with bounded proof evaluation.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option Elab.async false

def allocationPrefix (n : Nat) : List Binding :=
  (LaserFragment.fn_934.locals.zipIdx.take n).foldl (allocationStep 0) []

 theorem allocation_add (m n : Nat) : allocationPrefix (m+n) =
    (LaserFragment.fn_934.locals.zipIdx.drop m |>.take n).foldl (allocationStep 0)
      (allocationPrefix m) := by
  simp only [allocationPrefix,List.take_add,List.foldl_append]

 theorem allocation16 : allocationPrefix 16 =
    (indexedBindings LaserFragment.fn_934.locals).take 16 := by decide

 theorem allocation32 : allocationPrefix 32 =
    (indexedBindings LaserFragment.fn_934.locals).take 32 := by
  rw [show 32 = 16+16 from rfl,allocation_add,allocation16]
  decide

#print axioms allocation32
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
