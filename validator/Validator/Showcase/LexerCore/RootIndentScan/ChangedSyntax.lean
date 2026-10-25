import Validator.Showcase.LexerCore.RootIndentScan.Focus

/-!
[observed] Subtrees and focus routes of the frozen changed-indentation arms.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — exact push and pop statement boundaries.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules

def admission : Stmt := left indentationAndSeen
def seenReset : Stmt := right indentationAndSeen
def flatConditional : Stmt := right (right admission)
def trueArm : Stmt → Stmt | .ite _ _ yes _ => yes | _ => .skip
def falseArm : Stmt → Stmt | .ite _ _ _ no => no | _ => .skip
def tabConditional : Stmt := trueArm flatConditional
def pushConditional : Stmt := falseArm tabConditional
def pushBranch : Stmt := trueArm pushConditional
def popConditional : Stmt := falseArm pushConditional
def popBranch : Stmt := trueArm popConditional

def afterIndentTasks (rest : List Task) : List Task :=
  .stmt seenReset :: .stmt (right afterSnapshot) :: rest

def pushRoute : Focus := .left (.left (.right (.right (.yes (.no (.yes .here))))))
def popRoute : Focus := .left (.left (.right (.right (.yes (.no (.no (.yes .here)))))))
def emitRoute : Focus := .right (.right (.right (.right (.right .here))))

def pushCall : Stmt := right (right (right (right (right pushBranch))))

def popStart : Stmt := left popBranch
def popRest : Stmt := right popBranch

theorem push_call_shape : pushCall = .call [] "emit"
    [.buffer "toks",.value (.local "$callArgument196"),.value (.local "$callArgument197"),
     .value (.local "$callArgument198"),.value (.local "$callArgument199"),.inout (LexState.names "s@5117")]
      ⟨"lexer.lsr",257,9,[]⟩ := rfl

theorem pop_branch_shape : popBranch = .seq popStart popRest := rfl

end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
