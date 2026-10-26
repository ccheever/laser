import S4Homes.R3.Data.Build
import S4Homes.Recipe.Data.BinarySyntax

/-!
[observed] Port of the recursive writer law in `R3/Data/Build.lean`.
The unchanged primitive laws are reused directly; `binary_factor` shares the
existing operator suffix across the direct RHS cases.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved writer law through the atomic operand syntax.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3 Showcase.FragmentV1 FragmentV1Alloc
open R3.ExpressionProof (binaryAction)
export R3.Data (appendTail appendTail_assoc Tail tail_pure tail_lift tail_bind tail_emit tail_freshLabel tail_addNode tail_if tail_forIn tail_constant tail_memoryAt tail_slot tail_normalize tail_signedExtend tail_readHome tail_writeHome tail_bufferPart isolate tail_fieldAddress)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem tail_binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) :
    Tail (binaryAction ty op sign) := by
  cases op <;> unfold binaryAction
  all_goals (repeat' (first
    | exact tail_pure _
    | exact tail_emit _
    | exact tail_signedExtend _ _ _
    | exact tail_normalize _ _
    | apply tail_if
    | (dsimp only; split)
    | (refine tail_bind _ _ ?_ (fun _ => ?_))
    | (intro head tail; rfl)))

theorem tail_operand (ctx : Context) (depth : Nat) (rhs : Expr)
    (hb : Tail (recipeExpression ctx (depth+1) rhs)) :
    Tail (binaryOperand ctx depth rhs) := by
  unfold binaryOperand
  split
  all_goals try simp only [binaryOperand.fallback]
  all_goals (repeat' (first
    | assumption
    | exact tail_pure _
    | exact tail_emit _
    | exact tail_lift _
    | exact tail_constant _ _
    | exact tail_readHome _ _ _ _
    | exact tail_bufferPart _ _ _ _
    | exact tail_slot _ _ _ _
    | apply tail_if
    | (dsimp only; split)
    | (refine tail_bind _ _ ?_ (fun _ => ?_))))

attribute [local irreducible] recipeExpression binaryOperand binaryAction

theorem tail_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    Tail (recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · intro head tail; rfl
    · exact tail_bind _ _ (tail_lift _) (fun _ => tail_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact tail_constant _ _ | (intro head tail; rfl)
  | len buffer =>
    rw [recipeExpression]
    split
    · intro head tail; rfl
    · exact tail_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := tail_expression ctx (depth+1) arg
    rw [recipeExpression]
    split
    · intro head tail; rfl
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact tail_pure _
        | exact tail_emit _
        | exact tail_lift _
        | exact tail_normalize _ _
        | exact tail_signedExtend _ _ _
        | (refine tail_bind _ _ ?_ (fun value => ?_))
        | apply tail_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := tail_expression ctx (depth+1) lhs
    have hb := tail_expression ctx (depth+1) rhs
    rw [binary_factor]
    repeat' (first
      | assumption
      | exact tail_pure _
      | exact tail_lift _
      | exact tail_operand ctx depth rhs hb
      | exact tail_binaryAction _ _ _
      | apply tail_if
      | (refine tail_bind _ _ ?_ (fun _ => ?_))
      | (intro head tail; rfl))
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := tail_expression ctx (depth+1) lhs
    all_goals have hb := tail_expression ctx (depth+1) rhs
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro head tail; rfl)
    all_goals (repeat' (first
      | assumption
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_freshLabel
      | (refine tail_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := tail_expression ctx (depth+1) arg
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro head tail; rfl)
    all_goals (repeat' (first
      | assumption
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_lift _
      | exact tail_constant _ _
      | exact tail_normalize _ _
      | exact tail_signedExtend _ _ _
      | exact tail_freshLabel
      | (refine tail_bind _ _ ?_ (fun value => ?_))
      | apply tail_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> (intro head tail; rfl)
termination_by structural expr


#print axioms tail_expression
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
