import S4Shape.Callee.PrepCallerBounds
import Validator.Showcase.LexerLeaf.Scanners.AtCall

/-!
[observed] Changing only suspended caller bindings does not affect call
preparation's checks, arguments or allocation. It changes the saved stack tail.
-- @ref LLP 0002.003#118-s4-the-route — retain actual successful preparation in the target caller-bound obstruction.
-/
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

def padCallerTail (cell : Nat) (c : Config) : Config :=
  {c with callers := match c.callers with
    | [] => []
    | saved :: older => saved :: older.map (padCaller cell)}

theorem prepareCall_padCallers
    (prepared : prepareCall p caller dst name args = .ok entered) :
    prepareCall p (padCallers cell caller) dst name args = .ok (padCallerTail cell entered) := by
  have transport : prepareCall p (padCallers cell caller) dst name args =
      (prepareCall p caller dst name args).map (padCallerTail cell) := by
    unfold prepareCall
    simp only [padCallers,List.any_map,Function.comp_def,padCaller]
    repeat' (first | rfl | split | simp only [Bind.bind,Except.bind,Pure.pure,Except.pure,Except.map,padCallerTail])
  rw [transport,prepared]
  rfl

-- Future-cell padding still transports raw preparation, but no longer
-- transports EntryPair or Invocation (no_entryPair_padCallers).
#print axioms prepareCall_padCallers
end S4Shape.Callee
