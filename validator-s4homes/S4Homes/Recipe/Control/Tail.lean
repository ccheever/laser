import S4Homes.Recipe.Control.BinarySyntax
import S4Homes.R3.Build
import S4Homes.R3.Control.Tail
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.Control
open Simulation.Statements
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000


open R3.ExpressionProof (binaryAction)
attribute [local irreducible] S4Homes.recipeExpression

theorem tail_binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) :
    R3.Control.Tail (binaryAction ty op sign) := by
  cases op <;> unfold binaryAction
  all_goals (repeat' (first
    | exact R3.Control.tail_pure _
    | exact R3.Control.tail_emit _
    | exact R3.Control.tail_normalize _ _
    | exact R3.Control.tail_signedExtend _ _ _
    | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
    | apply R3.Control.tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

theorem tail_binaryOperand (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr)
    (right : R3.Control.Tail (recipeExpression ctx (depth+1) rhs)) :
    R3.Control.Tail (binaryOperand ctx depth rhs) := by
  unfold binaryOperand
  split
  all_goals (repeat' (first
    | assumption
    | exact R3.Control.tail_pure _
    | exact R3.Control.tail_emit _
    | exact R3.Control.tail_constant _ _
    | exact R3.Control.tail_readHome _ _ _ _
    | exact R3.Control.tail_bufferPart _ _ _ _
    | exact R3.Control.tail_slot _ _ _ _
    | exact R3.Control.tail_lift _
    | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
    | apply R3.Control.tail_if
    | (dsimp only; split)))

attribute [local irreducible] binaryOperand binaryAction

theorem tail_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) :
    R3.Control.Tail (S4Homes.recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [S4Homes.recipeExpression]
    split
    · intro head tail; rfl
    · exact R3.Control.tail_bind _ _ (R3.Control.tail_lift _) (fun _ => R3.Control.tail_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [S4Homes.recipeExpression] <;> split <;>
      first | exact R3.Control.tail_constant _ _ | (intro head tail; rfl)
  | len buffer =>
    rw [S4Homes.recipeExpression]
    split
    · intro head tail; rfl
    · exact R3.Control.tail_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := tail_expression ctx (depth+1) arg
    rw [S4Homes.recipeExpression]
    split
    · intro head tail; rfl
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact R3.Control.tail_pure _
        | exact R3.Control.tail_emit _
        | exact R3.Control.tail_lift _
        | exact R3.Control.tail_normalize _ _
        | exact R3.Control.tail_signedExtend _ _ _
        | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
        | apply R3.Control.tail_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := tail_expression ctx (depth+1) lhs
    have hb := tail_expression ctx (depth+1) rhs
    rw [binary_recipe]
    repeat' (first
      | assumption
      | exact tail_binaryOperand ctx depth rhs hb
      | exact tail_binaryAction _ _ _
      | exact R3.Control.tail_pure _
      | exact R3.Control.tail_lift _
      | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
      | apply R3.Control.tail_if
      | (intro head tail; rfl))
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := tail_expression ctx (depth+1) lhs
    all_goals have hb := tail_expression ctx (depth+1) rhs
    all_goals rw [S4Homes.recipeExpression]
    all_goals split
    all_goals try (intro head tail; rfl)
    all_goals (repeat' (first
      | assumption
      | exact R3.Control.tail_pure _
      | exact R3.Control.tail_emit _
      | exact R3.Control.tail_freshLabel
      | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := tail_expression ctx (depth+1) arg
    all_goals rw [S4Homes.recipeExpression]
    all_goals split
    all_goals try (intro head tail; rfl)
    all_goals (repeat' (first
      | assumption
      | exact R3.Control.tail_pure _
      | exact R3.Control.tail_emit _
      | exact R3.Control.tail_lift _
      | exact R3.Control.tail_constant _ _
      | exact R3.Control.tail_normalize _ _
      | exact R3.Control.tail_signedExtend _ _ _
      | exact R3.Control.tail_freshLabel
      | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
      | apply R3.Control.tail_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [S4Homes.recipeExpression]
    all_goals split <;> (intro head tail; rfl)
termination_by structural expr


theorem tail_prepareArgument (ctx : S4Homes.Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    R3.Control.Tail (S4Homes.recipePrepareArgument ctx callee param arg) := by
  unfold S4Homes.recipePrepareArgument
  split
  all_goals (repeat' (first
    | exact R3.Control.tail_pure _
    | exact R3.Control.tail_lift _
    | exact tail_expression _ _ _
    | exact R3.Control.tail_slot _ _ _ _
    | exact R3.Control.tail_homePointer _ _ _
    | exact R3.Control.tail_bufferPart _ _ _ _
    | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.Control.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.Control.tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

theorem tail_call (ctx : S4Homes.Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    R3.Control.Tail (S4Homes.recipeCall ctx path continuation destinations name args) := by
  unfold S4Homes.recipeCall
  repeat' (first
    | exact R3.Control.tail_pure _
    | exact R3.Control.tail_lift _
    | exact R3.Control.tail_spill _ _
    | exact R3.Control.tail_freshLabel
    | exact R3.Control.tail_emit _
    | exact R3.Control.tail_slot _ _ _ _
    | exact R3.Control.tail_writeHome _ _ _ _
    | exact tail_prepareArgument _ _ _ _
    | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.Control.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.Control.tail_if
    | (dsimp only; split)
    | (intro head tail; rfl))



theorem tail_statement (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : R3.Control.Tail (S4Homes.recipeStatement ctx path exits continuation stmt) := by
  induction stmt generalizing path exits continuation
  all_goals rw [S4Homes.recipeStatement]
  all_goals (repeat' (first
    | assumption
    | apply_assumption
    | exact R3.Control.tail_pure _
    | exact R3.Control.tail_lift _
    | exact R3.Control.tail_freshLabel
    | exact R3.Control.tail_emit _
    | exact R3.Control.tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact R3.Control.tail_writeHome _ _ _ _
    | exact R3.Control.tail_slot _ _ _ _
    | exact R3.Control.tail_memoryAt _ _ _ _ _
    | exact R3.Control.tail_fieldAddress _ _ _ _
    | exact tail_call _ _ _ _ _ _
    | (refine R3.Control.tail_bind _ _ ?_ (fun value => ?_))
    | (refine R3.Control.tail_forIn _ _ _ (fun value acc => ?_))
    | apply R3.Control.tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

#print axioms tail_statement
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
