import Validator.Showcase.LexerCore.RootSnapshot.Syntax

/-! [observed] Frozen declaration conditional and its one helper-call preparation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact declaration routing in the snapshot prefix.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot

def declPrep : Stmt := match declaration with | .ite p _ _ _ => p | _ => .skip
def declCond : Expr := match declaration with | .ite _ e _ _ => e | _ => .lit (.bool false)
def declYes : Stmt := match declaration with | .ite _ _ s _ => s | _ => .skip
def declA : Stmt := left declPrep
def declB : Stmt := left (right declPrep)
def declC : Stmt := left (right (right declPrep))
def declD : Stmt := right (right (right declPrep))
def declArgs : Stmt := match declD with | .ite _ _ s _ => left s | _ => .skip
def declResult : Stmt := match declD with | .ite _ _ s _ => right (right s) | _ => .skip

theorem declaration_shape : declaration = .ite declPrep declCond declYes .skip := rfl
theorem decl_prep_shape : declPrep = .seq declA (.seq declB (.seq declC declD)) := rfl
theorem declD_shape : declD = .ite .skip (.local "$shortCircuitLeft119")
    (.seq declArgs (.seq (.call ["$callResult123"] "declaration"
      [.buffer "b",.value (.local "$callArgument121"),.value (.local "$callArgument122")]
      ⟨"lexer.lsr",229,38,[]⟩) declResult)) .skip := rfl
theorem decl_result_shape : declResult = .assign "$shortCircuitResult120" (.local "$callResult123") := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
