import S4Homes.Recipe.Data.ControlBuild
import S4Homes.R3.Data.Metadata
import S4Homes.Recipe.Data.BinarySyntax

/-!
[observed] Port of the recursive writer law in `R3/Data/Metadata.lean`.
The unchanged primitive laws are reused directly; `binary_factor` shares the
existing operator suffix across the direct RHS cases.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved writer law through the atomic operand syntax.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3 Showcase.FragmentV1 FragmentV1Alloc
open R3.ExpressionProof (binaryAction)
export R3.Data (NoNodes nodes_pure nodes_lift nodes_bind nodes_emit nodes_freshLabel nodes_if nodes_forIn nodes_constant nodes_memoryAt nodes_slot nodes_normalize nodes_signedExtend nodes_readHome nodes_writeHome nodes_bufferPart)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem nodes_binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) :
    NoNodes (binaryAction ty op sign) := by
  cases op <;> unfold binaryAction
  all_goals (repeat' (first
    | exact nodes_pure _
    | exact nodes_emit _
    | exact nodes_signedExtend _ _ _
    | exact nodes_normalize _ _
    | apply nodes_if
    | (dsimp only; split)
    | (refine nodes_bind _ _ ?_ (fun _ => ?_))
    | (intro input value output h; cases h)))

theorem nodes_operand (ctx : Context) (depth : Nat) (rhs : Expr)
    (hb : NoNodes (recipeExpression ctx (depth+1) rhs)) :
    NoNodes (binaryOperand ctx depth rhs) := by
  unfold binaryOperand
  split
  all_goals try simp only [binaryOperand.fallback]
  all_goals (repeat' (first
    | assumption
    | exact nodes_pure _
    | exact nodes_emit _
    | exact nodes_lift _
    | exact nodes_constant _ _
    | exact nodes_readHome _ _ _ _
    | exact nodes_bufferPart _ _ _ _
    | exact nodes_slot _ _ _ _
    | apply nodes_if
    | (dsimp only; split)
    | (refine nodes_bind _ _ ?_ (fun _ => ?_))))

attribute [local irreducible] recipeExpression binaryOperand binaryAction

theorem nodes_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    NoNodes (recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · exact nodes_bind _ _ (nodes_lift _) (fun _ => nodes_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact nodes_constant _ _ | (intro input value output h; cases h)
  | len buffer =>
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · exact nodes_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := nodes_expression ctx (depth+1) arg
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact nodes_pure _
        | exact nodes_emit _
        | exact nodes_lift _
        | exact nodes_normalize _ _
        | exact nodes_signedExtend _ _ _
        | (refine nodes_bind _ _ ?_ (fun value => ?_))
        | apply nodes_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := nodes_expression ctx (depth+1) lhs
    have hb := nodes_expression ctx (depth+1) rhs
    rw [binary_factor]
    repeat' (first
      | assumption
      | exact nodes_pure _
      | exact nodes_lift _
      | exact nodes_operand ctx depth rhs hb
      | exact nodes_binaryAction _ _ _
      | apply nodes_if
      | (refine nodes_bind _ _ ?_ (fun _ => ?_))
      | (intro input value output h; cases h))
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := nodes_expression ctx (depth+1) lhs
    all_goals have hb := nodes_expression ctx (depth+1) rhs
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact nodes_pure _
      | exact nodes_emit _
      | exact nodes_freshLabel
      | (refine nodes_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := nodes_expression ctx (depth+1) arg
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact nodes_pure _
      | exact nodes_emit _
      | exact nodes_lift _
      | exact nodes_constant _ _
      | exact nodes_normalize _ _
      | exact nodes_signedExtend _ _ _
      | exact nodes_freshLabel
      | (refine nodes_bind _ _ ?_ (fun value => ?_))
      | apply nodes_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> (intro input value output h; cases h)
termination_by structural expr


#print axioms nodes_expression
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
