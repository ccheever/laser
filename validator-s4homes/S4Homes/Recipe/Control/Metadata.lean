import S4Homes.Recipe.Control.BinarySyntax
import S4Homes.Recipe.Control.Tail
import S4Homes.R3.Control.Metadata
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

theorem nodes_binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) :
    R3.Control.NoNodes (binaryAction ty op sign) := by
  cases op <;> unfold binaryAction
  all_goals (repeat' (first
    | exact R3.Control.nodes_pure _
    | exact R3.Control.nodes_emit _
    | exact R3.Control.nodes_normalize _ _
    | exact R3.Control.nodes_signedExtend _ _ _
    | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))
    | apply R3.Control.nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h)))

theorem nodes_binaryOperand (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr)
    (right : R3.Control.NoNodes (recipeExpression ctx (depth+1) rhs)) :
    R3.Control.NoNodes (binaryOperand ctx depth rhs) := by
  unfold binaryOperand
  split
  all_goals (repeat' (first
    | assumption
    | exact R3.Control.nodes_pure _
    | exact R3.Control.nodes_emit _
    | exact R3.Control.nodes_constant _ _
    | exact R3.Control.nodes_readHome _ _ _ _
    | exact R3.Control.nodes_bufferPart _ _ _ _
    | exact R3.Control.nodes_slot _ _ _ _
    | exact R3.Control.nodes_lift _
    | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))
    | apply R3.Control.nodes_if
    | (dsimp only; split)))

attribute [local irreducible] binaryOperand binaryAction

theorem nodes_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) :
    R3.Control.NoNodes (S4Homes.recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [S4Homes.recipeExpression]
    split
    · intro input value output h; cases h
    · exact R3.Control.nodes_bind _ _ (R3.Control.nodes_lift _) (fun _ => R3.Control.nodes_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [S4Homes.recipeExpression] <;> split <;>
      first | exact R3.Control.nodes_constant _ _ | (intro input value output h; cases h)
  | len buffer =>
    rw [S4Homes.recipeExpression]
    split
    · intro input value output h; cases h
    · exact R3.Control.nodes_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := nodes_expression ctx (depth+1) arg
    rw [S4Homes.recipeExpression]
    split
    · intro input value output h; cases h
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact R3.Control.nodes_pure _
        | exact R3.Control.nodes_emit _
        | exact R3.Control.nodes_lift _
        | exact R3.Control.nodes_normalize _ _
        | exact R3.Control.nodes_signedExtend _ _ _
        | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))
        | apply R3.Control.nodes_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := nodes_expression ctx (depth+1) lhs
    have hb := nodes_expression ctx (depth+1) rhs
    rw [binary_recipe]
    repeat' (first
      | assumption
      | exact nodes_binaryOperand ctx depth rhs hb
      | exact nodes_binaryAction _ _ _
      | exact R3.Control.nodes_pure _
      | exact R3.Control.nodes_lift _
      | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))
      | apply R3.Control.nodes_if
      | (intro input value output h; cases h))
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := nodes_expression ctx (depth+1) lhs
    all_goals have hb := nodes_expression ctx (depth+1) rhs
    all_goals rw [S4Homes.recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact R3.Control.nodes_pure _
      | exact R3.Control.nodes_emit _
      | exact R3.Control.nodes_freshLabel
      | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := nodes_expression ctx (depth+1) arg
    all_goals rw [S4Homes.recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact R3.Control.nodes_pure _
      | exact R3.Control.nodes_emit _
      | exact R3.Control.nodes_lift _
      | exact R3.Control.nodes_constant _ _
      | exact R3.Control.nodes_normalize _ _
      | exact R3.Control.nodes_signedExtend _ _ _
      | exact R3.Control.nodes_freshLabel
      | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))
      | apply R3.Control.nodes_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [S4Homes.recipeExpression]
    all_goals split <;> (intro input value output h; cases h)
termination_by structural expr


theorem nodes_prepareArgument (ctx : S4Homes.Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    R3.Control.NoNodes (S4Homes.recipePrepareArgument ctx callee param arg) := by
  unfold S4Homes.recipePrepareArgument
  split
  all_goals (repeat' (first
    | exact R3.Control.nodes_pure _
    | exact R3.Control.nodes_lift _
    | exact nodes_expression _ _ _
    | exact R3.Control.nodes_slot _ _ _ _
    | exact R3.Control.nodes_homePointer _ _ _
    | exact R3.Control.nodes_bufferPart _ _ _ _
    | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))
    | (refine R3.Control.nodes_forIn _ _ _ (fun value acc => ?_))
    | apply R3.Control.nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl)))

theorem nodes_call (ctx : S4Homes.Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    R3.Control.NoNodes (S4Homes.recipeCall ctx path continuation destinations name args) := by
  unfold S4Homes.recipeCall
  repeat' (first
    | exact R3.Control.nodes_pure _
    | exact R3.Control.nodes_lift _
    | exact R3.Control.nodes_spill _ _
    | exact R3.Control.nodes_freshLabel
    | exact R3.Control.nodes_emit _
    | exact R3.Control.nodes_slot _ _ _ _
    | exact R3.Control.nodes_writeHome _ _ _ _
    | exact nodes_prepareArgument _ _ _ _
    | (refine R3.Control.nodes_bind _ _ ?_ (fun value => ?_))
    | (refine R3.Control.nodes_forIn _ _ _ (fun value acc => ?_))
    | apply R3.Control.nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h <;> rfl))

#print axioms nodes_call
end Validator.Lower.FragmentV1.S4Homes.Recipe.Control
