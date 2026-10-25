import Validator.Showcase.LexerCore.RootSnapshot.DeclarationSyntax

/-! [observed] The two frozen declaration-newline arms and depth reset.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — keep the explicit last-token newline stores.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot

def depthSetup : Stmt := left declYes
def depthAssign : Stmt := left (right declYes)
def newlineChoice : Stmt := right (right declYes)
def choicePrep : Stmt := match newlineChoice with | .ite p _ _ _ => p | _ => .skip
def choiceCond : Expr := match newlineChoice with | .ite _ e _ _ => e | _ => .lit (.bool false)
def manualNewline : Stmt := match newlineChoice with | .ite _ _ s _ => s | _ => .skip
def fallbackNewline : Stmt := match newlineChoice with | .ite _ _ _ s => s | _ => .skip

theorem declYes_shape : declYes = .seq depthSetup (.seq depthAssign newlineChoice) := rfl
theorem newline_choice_shape : newlineChoice = .ite choicePrep choiceCond manualNewline fallbackNewline := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
